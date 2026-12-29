package app.framewell.playback

import android.content.Context
import android.util.Log
import android.view.Surface
import androidx.media3.common.C
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import app.framewell.FramewellApp
import app.framewell.R
import app.framewell.diagnostics.LogLevel
import app.framewell.media.SurfaceDecoderQuirk
import app.framewell.model.Project
import app.framewell.model.Renderer
import app.framewell.preview.FrameTiming
import app.framewell.render.RenderOptions
import app.framewell.render.visual.GradeAssets
import app.framewell.ui.viewer.rendererReason
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

class PreviewController(context: Context, private val onFailure: (Throwable) -> Unit) {
    private val appContext = context.applicationContext
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val metrics = PlaybackMetrics()
    private val positionState = MutableStateFlow(0L)
    private val playingState = MutableStateFlow(false)
    private var content: PreviewContent? = null
    private var loaded: LoadedComposition? = null
    private var unloaded = false
    private var pendingUpdate: Job? = null
    private val fallbackState = MutableStateFlow(false)
    private val layerUnavailableState = MutableStateFlow<List<LayerUnavailableSpan>>(emptyList())
    private var failedLayered = false
    private var engine: PreviewEngine = compositionEngine(layered = false)
    private val playerState = MutableStateFlow(engine.player)
    private val softwareState = MutableStateFlow(false)
    private val activeRendererState = MutableStateFlow(Renderer.auto)
    private val softwareFallbackState = MutableStateFlow<String?>(null)
    private val failureState = MutableStateFlow<RendererFailure?>(null)
    private val programPolicyHandle = openProgramPolicy()
    private val programPolicyState = MutableStateFlow(programPolicySnapshot(programPolicyHandle))
    private val externalSoftwareActiveState = MutableStateFlow(false)
    private val externalProgramReasonState = MutableStateFlow<String?>(null)
    private val programOutputHeightState = MutableStateFlow<Int?>(null)
    private val softwarePlayback = SoftwarePlayback(
        appContext,
        scope,
        programPolicyHandle,
        ProgramFrameSource.Local,
        ::failSoftware,
    )
    private val externalSoftwarePlayback = SoftwarePlayback(
        appContext,
        scope,
        programPolicyHandle,
        ProgramFrameSource.External,
        ::failExternalSoftware,
    )
    private val audio = NativeAudio(appContext, scope, playingState, ::clockStopped) { failComposition(it, true) }
    private val clock = PreviewClock(audio) { engine }
    private var mediaSound = false
    private var activeRenderer = Renderer.auto
    private var externalProgram = false
    private var rendererOverride: Renderer? = null
    internal val openGl = OpenGlPlayback(appContext, scope, metrics) { failComposition(it, playingState.value) }
    private val monitor = PlaybackMonitor(
        scope, playingState, positionState, metrics, ::currentPositionUs,
        waiting = { !fallbackState.value && player.playWhenReady && player.playbackState == Player.STATE_BUFFERING },
        onStall = { failComposition(IllegalStateException("Preview stalled while buffering"), playingState.value) },
    )

    val activePlayer: StateFlow<Player> = playerState.asStateFlow()
    val player: Player get() = playerState.value
    val positionUs: StateFlow<Long> = positionState.asStateFlow()
    val playing: StateFlow<Boolean> = playingState.asStateFlow()
    val simplified: StateFlow<Boolean> = fallbackState.asStateFlow()
    internal val layerUnavailableSpans: StateFlow<List<LayerUnavailableSpan>> = layerUnavailableState.asStateFlow()
    val frameTiming: StateFlow<FrameTiming> = metrics.frameTiming
    val externalSoftwareActive: StateFlow<Boolean> = externalSoftwareActiveState.asStateFlow()
    val externalProgramReason: StateFlow<String?> = externalProgramReasonState.asStateFlow()
    val programOutputHeight: StateFlow<Int?> = programOutputHeightState.asStateFlow()
    internal val programSoftwareFrame: StateFlow<ProgramSoftwareFeed> = combine(
        programPolicyState,
        softwarePlayback.frame,
        softwarePlayback.renderGeneration,
        externalSoftwarePlayback.frame,
        externalSoftwarePlayback.renderGeneration,
    ) { policy, localFrame, localGeneration, externalFrame, externalGeneration ->
        val frame = when (policy.frameSource) {
            ProgramFrameSource.Local -> localFrame?.takeIf { it.generation == localGeneration }
            ProgramFrameSource.External -> externalFrame?.takeIf { it.generation == externalGeneration }
            ProgramFrameSource.None -> null
        }
        ProgramSoftwareFeed(policy.feedGeneration, frame)
    }.stateIn(scope, SharingStarted.Eagerly, ProgramSoftwareFeed(0L, null))
    val softwareActive: StateFlow<Boolean> = softwareState.asStateFlow()
    val rendererRoute: StateFlow<Renderer> = activeRendererState.asStateFlow()
    val softwareFallback: StateFlow<String?> = softwareFallbackState.asStateFlow()
    val softwareFrame: StateFlow<SoftwareFrame?> = softwarePlayback.frame
    internal fun requestSoftwareHdr(request: Int) {
        if (programPolicyState.value.frameSource == ProgramFrameSource.External) {
            externalSoftwarePlayback.requestHdr(request)
        } else {
            softwarePlayback.requestHdr(request)
        }
    }
    internal fun attachSoftwareSurface(surface: Surface, width: Int, height: Int) =
        softwarePlayback.attachSurface(surface, width, height)
    internal fun detachSoftwareSurface(surface: Surface) = softwarePlayback.detachSurface(surface)
    val rendererFailure: StateFlow<RendererFailure?> = failureState.asStateFlow()

    init {
        monitor.attach(engine.player)
        scope.launch { positionState.collect { openGl.show(it) } }
    }

    fun update(project: Project, options: RenderOptions): Boolean {
        pendingUpdate?.cancel()
        val next = PreviewContent(project, options)
        if (next.nativeVideo) return apply(next)
        val missing = GradeAssets.uncached(project)
        if (missing.isEmpty()) return apply(next)
        pendingUpdate = scope.launch {
            GradeAssets.preload(appContext, missing)
            apply(next)
        }
        return true
    }

    private fun apply(next: PreviewContent): Boolean {
        val previous = content
        val contentChanged = previous?.project != next.project || previous.options != next.options
        content = next
        if (previous?.project?.renderer != next.project.renderer) rendererOverride = null
        if (unloaded) return true
        val applied = applyAt(next, previous?.project, currentPositionUs(), playingState.value)
        if (contentChanged) invalidateProgramFeed()
        return applied
    }

    private fun applyAt(next: PreviewContent, previousProject: Project?, positionUs: Long, resume: Boolean): Boolean {
        val output = outputContent(next)
        val choice = effectiveRenderer(rendererOverride ?: output.project.renderer, output.nativeVideo, output.project)
        updateExternalProgram(output, positionUs, resume, choice, startFollowing = false)
        activeRenderer = choice.renderer
        activeRendererState.value = choice.renderer
        softwareFallbackState.value = choice.fallback
        choice.reason?.let { reason ->
            failRenderer(choice.renderer, appContext.getString(rendererReason(reason)), null, resume)
            return false
        }
        if (choice.renderer == Renderer.software) return applySoftwareAt(output, positionUs, resume)
        return applyCompositionAt(output, previousProject, positionUs, resume)
    }

    private fun applySoftwareAt(
        next: PreviewContent,
        positionUs: Long,
        resume: Boolean,
    ): Boolean {
        val changed = showSoftware(next, positionUs, resume)
        if (resume && failureState.value == null) {
            playExternalProgram(next)
        }
        return changed
    }

    private fun applyCompositionAt(
        next: PreviewContent,
        previousProject: Project?,
        positionUs: Long,
        resume: Boolean,
    ): Boolean {
        leaveSoftware()
        val key = next.loadIdentity()
        if (!fallbackState.value && loaded == key) {
            if (resume && failureState.value == null) {
                playExternalProgram(next)
            }
            return false
        }
        loaded = key
        if (next.nativeVideo) {
            if (!openGl.active.value) replaceEngine(compositionEngine(layered = false))
            fallbackState.value = false
            val reopened = openGl.load(next.project, next.options, positionUs)
            loadSound(next, positionUs, resume)
            if (resume && failureState.value == null) {
                playExternalProgram(next)
            }
            return reopened
        }
        audio.clear()
        mediaSound = false
        openGl.clear()
        selectEngine(next.project, previousProject, CompositionPreviewEngine.needsLayering(next.project))
        reload(positionUs, resume, next.options)
        if (resume && failureState.value == null) {
            playExternalProgram(next)
        }
        return true
    }

    private fun selectEngine(project: Project, previous: Project?, layered: Boolean) {
        val situation = EngineSituation(
            layered = layered,
            decoderAffected = SurfaceDecoderQuirk.affectsDefaultDecoder,
            fallbackActive = fallbackState.value,
            failedLayered = failedLayered,
            projectChanged = project != previous,
            engineSupports = engine.supports(project),
        )
        when (engineStep(situation)) {
            EngineStep.FallbackLayered -> useFallbackEngine(layered = true)
            EngineStep.ReplaceComposition -> {
                fallbackState.value = false
                replaceEngine(compositionEngine(layered))
            }
            EngineStep.Keep -> Unit
        }
    }

    private fun useFallbackEngine(layered: Boolean) {
        fallbackState.value = true
        layerUnavailableState.value = emptyList()
        failedLayered = layered
        replaceEngine(FallbackPreviewEngine(appContext, metrics, onFailure) { spans ->
            layerUnavailableState.value = spans
        })
    }

    internal fun setExternalProgram(active: Boolean, outputHeight: Int?) {
        val height = outputHeight?.takeIf { active && it > 0 }
        if (externalProgram == active && programOutputHeightState.value == height) return
        externalProgram = active
        programOutputHeightState.value = height
        val next = content
        if (next == null || unloaded) {
            applyProgramPolicy(clearProgramPolicy(programPolicyHandle))
            externalSoftwarePlayback.clear()
            invalidateProgramFeed()
            return
        }
        applyAt(next, next.project, currentPositionUs(), playingState.value)
        invalidateProgramFeed()
    }

    fun setPreviewFrameRate(fps: Float) = metrics.setPreviewFrameRate(fps)

    fun seekTo(timeUs: Long) {
        positionState.value = timeUs
        if (!unloaded) {
            val next = content
            if (softwareState.value) {
                seekSoftware(timeUs, playingState.value)
            } else if (next != null) {
                clock.seek(timeUs)
                seekExternalProgram(next, timeUs, playingState.value)
            }
        }
        invalidateProgramFeed()
    }

    fun setVolume(volume: Float) = audio.setVolume(volume)

    fun play() {
        if (unloaded) return
        if (softwareState.value) return playSoftware()
        if (audio.active) {
            if (audio.play()) content?.let(::playExternalProgram)
            return
        }
        if (isAtEnd(player.currentPosition, player.duration.takeIf { it != C.TIME_UNSET })) seekTo(0L)
        player.play()
        content?.let(::playExternalProgram)
    }

    fun pause() {
        if (softwareState.value) pauseSoftware() else {
            clock.stop()
            pauseExternalProgram(clock.positionUs())
        }
    }

    fun dismissRendererFailure() {
        failureState.value = null
    }

    fun retryRenderer() {
        val failure = failureState.value ?: return
        failureState.value = null
        restart(failure.resume)
    }

    fun switchToSoftwareRenderer() {
        val failure = failureState.value ?: return
        failureState.value = null
        rendererOverride = Renderer.software
        restart(failure.resume)
    }

    fun useProjectRenderer() {
        rendererOverride = null
        restart(resume = playingState.value)
    }

    fun release() {
        audio.release()
        engine.release()
        openGl.release()
        softwarePlayback.release()
        externalSoftwarePlayback.release()
        closeProgramPolicy(programPolicyHandle)
        scope.cancel()
    }

    fun unload() {
        pendingUpdate?.cancel()
        pendingUpdate = null
        if (unloaded || content == null) return
        unloaded = true
        loaded = null
        pausePlayback()
        audio.clear()
        mediaSound = false
        softwarePlayback.stop()
        applyProgramPolicy(clearProgramPolicy(programPolicyHandle))
        externalSoftwarePlayback.clear()
        openGl.clear()
        softwarePlayback.releaseDecoders()
        externalSoftwarePlayback.releaseDecoders()
        fallbackState.value = false
        replaceEngine(compositionEngine(layered = false))
    }

    fun restore() {
        if (!unloaded) return
        unloaded = false
        restart(resume = false)
    }

    fun close() {
        pendingUpdate?.cancel()
        pendingUpdate = null
        unload()
        softwarePlayback.clear()
        softwareState.value = false
        softwareFallbackState.value = null
        audio.clear()
        content = null
        positionState.value = 0L
        playingState.value = false
        failureState.value = null
        rendererOverride = null
        applyProgramPolicy(clearProgramPolicy(programPolicyHandle))
        externalSoftwarePlayback.clear()
        externalProgram = false
        programOutputHeightState.value = null
        unloaded = false
    }

    fun releaseDecoders() {
        softwarePlayback.releaseDecoders()
        externalSoftwarePlayback.releaseDecoders()
        openGl.releaseDecoders()
    }

    private fun restart(resume: Boolean) {
        val current = content ?: return
        loaded = null
        audio.clear()
        applyAt(current, current.project, positionState.value, resume)
    }

    private fun loadSound(next: PreviewContent, positionUs: Long, resume: Boolean) {
        if (next.nativeAudio) {
            if (mediaSound) replaceEngine(compositionEngine(layered = false))
            mediaSound = false
            audio.load(next.project, positionUs, resume)
        } else {
            audio.clear()
            mediaSound = true
            reload(positionUs, resume, next.options.copy(includeVideo = false))
        }
    }

    private fun reload(positionUs: Long, resume: Boolean, options: RenderOptions) {
        val current = content ?: return
        Log.i(TAG, "Composition load at ${positionUs}us, proxies=${options.useProxies}, heightLimit=${options.heightLimit}")
        try {
            engine.load(current.project, options, positionUs)
            player.playWhenReady = resume
        } catch (error: RuntimeException) {
            if (fallbackState.value) onFailure(error) else failComposition(error, resume)
        }
    }

    private fun compositionEngine(layered: Boolean): PreviewEngine =
        CompositionPreviewEngine(appContext, metrics, ::onCompositionFailure, layered)

    private fun onCompositionFailure(error: PlaybackException) {
        if (!fallbackState.value) failComposition(error, playingState.value)
    }

    private fun failComposition(cause: Throwable, resume: Boolean) {
        failRenderer(activeRenderer, internalFailureText(), cause, resume)
    }

    private fun failSoftware(cause: Throwable) {
        failRenderer(Renderer.software, internalFailureText(), cause, playingState.value)
    }

    private fun failExternalSoftware(cause: Throwable) {
        applyProgramPolicy(failProgramPolicy(programPolicyHandle))
        externalSoftwarePlayback.clear()
        Log.w(TAG, "External Program software preview failed", cause)
    }

    private fun failRenderer(renderer: Renderer, what: String, cause: Throwable?, resume: Boolean) {
        if (failureState.value != null) return
        Log.w(TAG, "Preview on $renderer failed: $what", cause)
        val detail = cause?.message?.let { " ($it)" }.orEmpty()
        (appContext as FramewellApp).diagnostics.record(LogLevel.ERROR, "preview", "$renderer failed: $what$detail")
        pausePlayback()
        failureState.value = RendererFailure(renderer, what, resume, rendererFailureOffersSwitch(renderer))
    }

    private fun pausePlayback() {
        if (softwareState.value) pauseSoftware() else {
            clock.stop()
            pauseExternalProgram(clock.positionUs())
        }
        positionState.value = currentPositionUs()
    }

    private fun clockStopped() {
        if (softwareState.value) softwarePlayback.stop()
        pauseExternalProgram(clock.positionUs())
        positionState.value = currentPositionUs()
    }

    private fun showSoftware(next: PreviewContent, timeUs: Long, resume: Boolean): Boolean {
        if (!softwareState.value) enterSoftware()
        val identity = next.loadIdentity()
        if (loaded == identity) return false
        loaded = identity
        softwarePlayback.show(next.project, timeUs, next.options.useProxies, programOutputHeightState.value)
        loadSound(next, timeUs, false)
        positionState.value = timeUs
        if (resume) playSoftware()
        return true
    }

    private fun enterSoftware() {
        openGl.clear()
        clock.stop()
        audio.clear()
        mediaSound = false
        playingState.value = false
        fallbackState.value = false
        loaded = null
        replaceEngine(compositionEngine(layered = false))
        softwareState.value = true
    }

    private fun leaveSoftware() {
        if (!softwareState.value) return
        clock.stop()
        softwarePlayback.clear()
        softwareState.value = false
        loaded = null
    }

    private fun playSoftware(resetAtEnd: Boolean = true) {
        val current = content ?: return
        val start = positionState.value
        val from = if (resetAtEnd && start >= current.project.durationUs) 0L else start
        clock.seek(from)
        if (audio.active) {
            if (!audio.play()) return
        } else {
            player.play()
            playingState.value = true
        }
        playExternalProgram(current)
        softwarePlayback.play(
            current.project,
            current.options.useProxies,
            clock::positionUs,
            clock::ended,
            ::stoppedAtEnd,
            programOutputHeightState.value,
        )
    }

    private fun stoppedAtEnd() {
        clock.stop()
        playingState.value = false
        positionState.value = softwarePlayback.positionUs()
    }

    private fun pauseSoftware() {
        clock.stop()
        softwarePlayback.stop()
        pauseExternalProgram(clock.positionUs())
        playingState.value = false
        positionState.value = softwarePlayback.positionUs()
    }

    private fun seekSoftware(timeUs: Long, resume: Boolean) {
        val current = content ?: return
        if (resume) {
            clock.stop()
            softwarePlayback.stop()
            playingState.value = false
        }
        clock.seek(timeUs)
        positionState.value = timeUs
        softwarePlayback.show(current.project, timeUs, current.options.useProxies, programOutputHeightState.value)
        seekExternalProgram(current, timeUs, resume = false)
        if (resume) playSoftware(resetAtEnd = false)
    }

    private fun currentPositionUs(): Long =
        if (softwareState.value) softwarePlayback.positionUs() else clock.positionUs()

    private fun invalidateProgramFeed() {
        applyProgramPolicy(invalidateProgramFeed(programPolicyHandle))
    }

    private fun updateExternalProgram(
        next: PreviewContent,
        timeUs: Long,
        resume: Boolean,
        choice: EffectiveRenderer,
        startFollowing: Boolean = true,
    ) {
        val decision =
            if (externalProgram && (next.options.disableEffects || choice.reason != null)) {
                next.externalSoftwareDecision
            } else {
                null
            }
        val plan = updateProgramPolicy(
            programPolicyHandle,
            next.externalProgramIdentity,
            externalProgram,
            decision?.supported ?: (choice.reason == null),
            decision?.reason,
            choice.renderer,
            choice.reason,
            next.options.disableEffects,
            timeUs,
        )
        applyProgramPolicy(plan.snapshot)
        if (plan.clearFrame) externalSoftwarePlayback.clear()
        plan.renderAtUs?.let { renderExternalProgramAt(next, it) }
        if (resume && startFollowing) playExternalProgram(next)
        else if (!resume) pauseExternalProgram(timeUs)
    }

    private fun outputContent(next: PreviewContent): PreviewContent {
        val height = programOutputHeightState.value ?: return next
        if (next.options.heightLimit == height) return next
        return PreviewContent(next.project, next.options.copy(heightLimit = height))
    }

    private fun playExternalProgram(next: PreviewContent) {
        val policy = programPolicyState.value
        if (!policy.active || policy.frameSource != ProgramFrameSource.External) return
        if (!playProgramPolicy(programPolicyHandle)) return
        val output = outputContent(next)
        externalSoftwarePlayback.play(
            output.project,
            output.options.useProxies,
            clock::positionUs,
            clock::ended,
            onEnd = {
                pauseProgramPolicy(programPolicyHandle)
                renderExternalProgramAt(output, output.project.durationUs)
            },
            outputHeight = programOutputHeightState.value,
        )
    }

    private fun pauseExternalProgram(timeUs: Long) {
        if (!pauseProgramPolicy(programPolicyHandle)) return
        externalSoftwarePlayback.stop()
        content?.let { renderExternalProgramAt(it, timeUs) }
    }

    private fun seekExternalProgram(next: PreviewContent, timeUs: Long, resume: Boolean) {
        val plan = seekProgramPolicy(programPolicyHandle, next.externalProgramIdentity, timeUs, resume)
        applyProgramPolicy(plan.snapshot)
        externalSoftwarePlayback.stop()
        if (resume) playExternalProgram(next)
        else plan.renderAtUs?.let { renderExternalProgramAt(next, it) }
    }

    private fun renderExternalProgramAt(next: PreviewContent, timeUs: Long) {
        val output = outputContent(next)
        externalSoftwarePlayback.show(
            output.project,
            timeUs,
            output.options.useProxies,
            programOutputHeightState.value,
        )
    }

    private fun applyProgramPolicy(snapshot: ProgramPolicySnapshot) {
        programPolicyState.value = snapshot
        externalSoftwareActiveState.value = snapshot.externalSoftware
        externalProgramReasonState.value = snapshot.reason
    }

    private fun internalFailureText(): String = appContext.getString(R.string.renderer_failed_internal)

    private fun replaceEngine(next: PreviewEngine) {
        if (next !is FallbackPreviewEngine) layerUnavailableState.value = emptyList()
        engine.release()
        engine = next
        monitor.attach(next.player)
        playerState.value = next.player
    }

    private companion object {
        const val TAG = "PreviewController"
    }
}

data class RendererFailure(val renderer: Renderer, val what: String, val resume: Boolean, val offersSwitch: Boolean)

internal data class ProgramSoftwareFeed(val generation: Long, val frame: SoftwareFrame?)
