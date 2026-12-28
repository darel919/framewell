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
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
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
    private val softwareFallbackState = MutableStateFlow<String?>(null)
    private val failureState = MutableStateFlow<RendererFailure?>(null)
    private val softwarePlayback = SoftwarePlayback(appContext, scope, ::failSoftware)
    private val audio = NativeAudio(appContext, scope, playingState, ::clockStopped) { failComposition(it, true) }
    private val clock = PreviewClock(audio) { engine }
    private var mediaSound = false
    private var activeRenderer = Renderer.auto
    private var externalProgram = false
    private var externalSoftwareFailed = false
    private val externalSoftwareState = MutableStateFlow(false)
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
    val externalSoftwareActive: StateFlow<Boolean> = externalSoftwareState.asStateFlow()
    val softwareActive: StateFlow<Boolean> = softwareState.asStateFlow()
    val softwareFallback: StateFlow<String?> = softwareFallbackState.asStateFlow()
    val softwareFrame: StateFlow<SoftwareFrame?> = softwarePlayback.frame
    internal fun requestSoftwareHdr(request: Int) = softwarePlayback.requestHdr(request)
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
        content = next
        if (previous?.project?.renderer != next.project.renderer) rendererOverride = null
        if (unloaded) return true
        return applyAt(next, previous?.project, currentPositionUs(), playingState.value)
    }

    private fun applyAt(next: PreviewContent, previousProject: Project?, positionUs: Long, resume: Boolean): Boolean {
        val choice = effectiveRenderer(rendererOverride ?: next.project.renderer, next.nativeVideo, next.project)
        activeRenderer = choice.renderer
        softwareFallbackState.value = choice.fallback
        choice.reason?.let { reason ->
            failRenderer(choice.renderer, appContext.getString(rendererReason(reason)), null, resume)
            return false
        }
        val external = choice.renderer != Renderer.software && useExternalSoftware(next)
        externalSoftwareState.value = external
        if (external || choice.renderer == Renderer.software) return showSoftware(next, positionUs, resume)
        leaveSoftware()
        val key = next.loadIdentity()
        if (!fallbackState.value && loaded == key) return false
        loaded = key
        if (next.nativeVideo) {
            if (!openGl.active.value) replaceEngine(compositionEngine(layered = false))
            fallbackState.value = false
            val reopened = openGl.load(next.project, next.options, positionUs)
            loadSound(next, positionUs, resume)
            return reopened
        }
        audio.clear()
        mediaSound = false
        openGl.clear()
        selectEngine(next.project, previousProject, CompositionPreviewEngine.needsLayering(next.project))
        reload(positionUs, resume, next.options)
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

    internal fun setExternalProgram(active: Boolean) {
        if (externalProgram == active) return
        externalProgram = active
        if (!active) externalSoftwareFailed = false
        val next = content ?: return
        if (unloaded || failureState.value != null || (!externalSoftwareState.value && softwareState.value)) return
        if (externalSoftwareState.value == useExternalSoftware(next)) return
        applyAt(next, next.project, currentPositionUs(), playingState.value)
    }

    private fun useExternalSoftware(next: PreviewContent): Boolean =
        externalProgram && !externalSoftwareFailed && !next.options.disableEffects && next.externalSoftware

    fun setPreviewFrameRate(fps: Float) = metrics.setPreviewFrameRate(fps)

    fun seekTo(timeUs: Long) {
        if (!unloaded) {
            if (softwareState.value) seekSoftware(timeUs) else if (content != null) clock.seek(timeUs)
        }
        positionState.value = timeUs
    }

    fun setVolume(volume: Float) = audio.setVolume(volume)

    fun play() {
        if (unloaded) return
        if (softwareState.value) return playSoftware()
        if (audio.active) {
            audio.play()
            return
        }
        if (isAtEnd(player.currentPosition, player.duration.takeIf { it != C.TIME_UNSET })) seekTo(0L)
        player.play()
    }

    fun pause() {
        if (softwareState.value) pauseSoftware() else clock.stop()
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
        openGl.clear()
        softwarePlayback.releaseDecoders()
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
        externalSoftwareState.value = false
        externalSoftwareFailed = false
        unloaded = false
    }

    fun releaseDecoders() {
        softwarePlayback.releaseDecoders()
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
        val next = content
        if (externalSoftwareState.value && next != null) {
            Log.w(TAG, "External Program software preview failed; restoring editor preview", cause)
            externalSoftwareFailed = true
            applyAt(next, next.project, currentPositionUs(), playingState.value)
            return
        }
        failRenderer(Renderer.software, internalFailureText(), cause, playingState.value)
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
        if (softwareState.value) pauseSoftware() else clock.stop()
        positionState.value = currentPositionUs()
    }

    private fun clockStopped() {
        if (softwareState.value) softwarePlayback.stop()
        positionState.value = currentPositionUs()
    }

    private fun showSoftware(next: PreviewContent, timeUs: Long, resume: Boolean): Boolean {
        if (!softwareState.value) enterSoftware()
        val identity = next.loadIdentity()
        if (loaded == identity) return false
        loaded = identity
        softwarePlayback.show(next.project, timeUs, next.options.useProxies)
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

    private fun playSoftware() {
        val current = content ?: return
        val start = positionState.value
        val from = if (start >= current.project.durationUs) 0L else start
        clock.seek(from)
        if (audio.active) {
            if (!audio.play()) return
        } else {
            player.play()
            playingState.value = true
        }
        softwarePlayback.play(
            current.project,
            current.options.useProxies,
            clock::positionUs,
            clock::ended,
            ::stoppedAtEnd,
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
        playingState.value = false
        positionState.value = softwarePlayback.positionUs()
    }

    private fun seekSoftware(timeUs: Long) {
        val current = content ?: return
        if (playingState.value) pauseSoftware()
        clock.seek(timeUs)
        softwarePlayback.show(current.project, timeUs, current.options.useProxies)
    }

    private fun currentPositionUs(): Long =
        if (softwareState.value) softwarePlayback.positionUs() else clock.positionUs()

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
