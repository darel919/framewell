package app.framewell.playback

import android.content.Context
import android.os.SystemClock
import android.util.Log
import androidx.media3.common.C
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import app.framewell.FramewellApp
import app.framewell.R
import app.framewell.diagnostics.LogLevel
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.SurfaceDecoderQuirk
import app.framewell.model.Project
import app.framewell.model.Renderer
import app.framewell.preview.FrameTiming
import app.framewell.render.OutputFormat
import app.framewell.render.RenderOptions
import app.framewell.render.visual.GradeAssets
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.put

class PreviewController(context: Context, private val onFailure: (Throwable) -> Unit) {
    private val appContext = context.applicationContext
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val metrics = PlaybackMetrics()
    private val positionState = MutableStateFlow(0L)
    private val playingState = MutableStateFlow(false)
    private var content: Content? = null
    private var loaded: LoadedComposition? = null
    private var unloaded = false
    private var pendingUpdate: Job? = null
    private val fallbackState = MutableStateFlow(false)
    private var failedLayered = false
    private var bufferingSinceMs: Long? = null
    private var engine: PreviewEngine = compositionEngine(layered = false)
    private val playerState = MutableStateFlow(engine.player)
    private val softwareState = MutableStateFlow(false)
    private val failureState = MutableStateFlow<RendererFailure?>(null)
    private val softwarePlayback = SoftwarePlayback(appContext, scope, ::failSoftware)
    private var rendererOverride: Renderer? = null

    val activePlayer: StateFlow<Player> = playerState.asStateFlow()
    val player: Player get() = playerState.value
    val positionUs: StateFlow<Long> = positionState.asStateFlow()
    val playing: StateFlow<Boolean> = playingState.asStateFlow()
    val simplified: StateFlow<Boolean> = fallbackState.asStateFlow()
    val frameTiming: StateFlow<FrameTiming> = metrics.frameTiming
    val softwareActive: StateFlow<Boolean> = softwareState.asStateFlow()
    val softwareFrame: StateFlow<SoftwareFrame?> = softwarePlayback.frame
    val rendererFailure: StateFlow<RendererFailure?> = failureState.asStateFlow()

    init {
        attach(engine.player)
        scope.launch { samplePosition() }
        scope.launch { sampleMetrics() }
    }

    fun update(project: Project, options: RenderOptions): Boolean {
        pendingUpdate?.cancel()
        val missing = GradeAssets.uncached(project)
        if (missing.isEmpty()) return apply(Content(project, options))
        pendingUpdate = scope.launch {
            GradeAssets.preload(missing)
            apply(Content(project, options))
        }
        return true
    }

    private fun apply(next: Content): Boolean {
        val previous = content
        content = next
        if (previous?.project?.renderer != next.project.renderer) rendererOverride = null
        if (unloaded) return true
        return applyAt(next, previous?.project, currentPositionUs(), player.playWhenReady)
    }

    private fun applyAt(next: Content, previousProject: Project?, positionUs: Long, resume: Boolean): Boolean {
        val choice = effectiveRenderer(rendererOverride ?: next.project.renderer)
        choice.reason?.let { reason ->
            failRenderer(choice.renderer, reasonText(reason), null, resume)
            return false
        }
        if (choice.renderer == Renderer.software) return showSoftware(next.project, positionUs)
        leaveSoftware()
        val key = LoadedComposition(next.project, loadIdentity(next))
        if (!fallbackState.value && loaded == key) return false
        loaded = key
        val layered = CompositionPreviewEngine.needsLayering(next.project)
        selectEngine(next.project, previousProject, layered)
        reload(positionUs, resume)
        return true
    }

    private fun loadIdentity(next: Content): JsonElement {
        val format = OutputFormat.of(next.project, next.options)
        return askCore("render", "loadIdentity") {
            put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), next.project))
            put("useProxies", next.options.useProxies)
            put("disableEffects", next.options.disableEffects)
            put("outputWidth", format.width)
            put("outputHeight", format.height)
        }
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
        failedLayered = layered
        replaceEngine(FallbackPreviewEngine(appContext, metrics, onFailure))
    }

    fun setPreviewFrameRate(fps: Float) = metrics.setPreviewFrameRate(fps)

    fun seekTo(timeUs: Long) {
        if (!unloaded) {
            if (softwareState.value) seekSoftware(timeUs) else if (content != null) engine.seekTo(timeUs)
        }
        positionState.value = timeUs
    }

    fun play() {
        if (unloaded) return
        if (softwareState.value) return playSoftware()
        if (isAtEnd(player.currentPosition, player.duration.takeIf { it != C.TIME_UNSET })) seekTo(0L)
        player.play()
    }

    fun pause() {
        if (softwareState.value) pauseSoftware() else player.pause()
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
        engine.release()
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
        softwarePlayback.stop()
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
        content = null
        positionState.value = 0L
        playingState.value = false
        failureState.value = null
        rendererOverride = null
        unloaded = false
    }

    fun releaseDecoders() = softwarePlayback.releaseDecoders()

    private fun restart(resume: Boolean) {
        val current = content ?: return
        loaded = null
        applyAt(current, current.project, positionState.value, resume)
        if (resume && softwareState.value) playSoftware()
    }

    private fun reload(positionUs: Long, resume: Boolean) {
        val current = content ?: return
        val options = current.options
        Log.i(TAG, "Composition load at ${positionUs}us, proxies=${options.useProxies}, heightLimit=${options.heightLimit}")
        try {
            engine.load(current.project, current.options, positionUs)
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
        failRenderer(Renderer.openGlEs, messageOf(cause), cause, resume)
    }

    private fun failSoftware(cause: Throwable) {
        failRenderer(Renderer.software, messageOf(cause), cause, playingState.value)
    }

    private fun failRenderer(renderer: Renderer, what: String, cause: Throwable?, resume: Boolean) {
        if (failureState.value != null) return
        Log.w(TAG, "Preview on $renderer failed: $what", cause)
        (appContext as FramewellApp).diagnostics.record(LogLevel.ERROR, "preview", "$renderer failed: $what")
        pausePlayback()
        failureState.value = RendererFailure(renderer, what, resume, rendererFailureOffersSwitch(renderer))
    }

    private fun pausePlayback() {
        if (softwareState.value) pauseSoftware() else player.pause()
        positionState.value = currentPositionUs()
    }

    private fun showSoftware(project: Project, timeUs: Long): Boolean {
        if (!softwareState.value) enterSoftware()
        softwarePlayback.show(project, timeUs)
        return true
    }

    private fun enterSoftware() {
        player.pause()
        playingState.value = false
        fallbackState.value = false
        loaded = null
        replaceEngine(compositionEngine(layered = false))
        softwareState.value = true
    }

    private fun leaveSoftware() {
        if (!softwareState.value) return
        softwarePlayback.clear()
        softwareState.value = false
        loaded = null
    }

    private fun playSoftware() {
        val current = content ?: return
        val start = positionState.value
        val from = if (start >= current.project.durationUs) 0L else start
        playingState.value = true
        softwarePlayback.play(current.project, from) { stoppedAtEnd() }
    }

    private fun stoppedAtEnd() {
        playingState.value = false
        positionState.value = softwarePlayback.positionUs()
    }

    private fun pauseSoftware() {
        softwarePlayback.stop()
        playingState.value = false
        positionState.value = softwarePlayback.positionUs()
    }

    private fun seekSoftware(timeUs: Long) {
        val current = content ?: return
        if (playingState.value) pauseSoftware()
        softwarePlayback.show(current.project, timeUs)
    }

    private fun currentPositionUs(): Long =
        if (softwareState.value) softwarePlayback.positionUs() else engine.positionUs()

    private fun reasonText(reason: String): String = appContext.getString(
        when (reason) {
            "vulkanNotBuilt" -> R.string.renderer_reason_vulkan_not_built
            else -> R.string.error_unexpected
        },
    )

    private fun messageOf(cause: Throwable): String = cause.message ?: appContext.getString(R.string.error_unexpected)

    private fun replaceEngine(next: PreviewEngine) {
        bufferingSinceMs = null
        engine.release()
        engine = next
        attach(next.player)
        playerState.value = next.player
    }

    private fun attach(target: Player) {
        target.addListener(object : Player.Listener {
            override fun onPlayWhenReadyChanged(playWhenReady: Boolean, reason: Int) = publishPlaying(target)

            override fun onPlaybackStateChanged(playbackState: Int) {
                if (playbackState == Player.STATE_ENDED) target.playWhenReady = false
                publishPlaying(target)
            }
        })
    }

    private fun publishPlaying(target: Player) {
        if (target === engine.player) playingState.value = target.playWhenReady
    }

    private suspend fun samplePosition() {
        playingState.collectLatest { playing ->
            if (playing) {
                pollPosition()
            } else {
                bufferingSinceMs = null
                positionState.value = currentPositionUs()
            }
        }
    }

    private suspend fun pollPosition() {
        while (true) {
            positionState.value = currentPositionUs()
            checkForStall()
            delay(PLAYING_INTERVAL_MS)
        }
    }

    private fun checkForStall() {
        val waiting = !fallbackState.value && player.playWhenReady && player.playbackState == Player.STATE_BUFFERING
        val step = stallStep(waiting, bufferingSinceMs, SystemClock.elapsedRealtime())
        bufferingSinceMs = step.sinceMs
        if (step.stalled) failComposition(IllegalStateException("Preview stalled while buffering"), playingState.value)
    }

    private suspend fun sampleMetrics() {
        playingState.collectLatest { playing ->
            if (playing) pollMetrics() else metrics.idle()
        }
    }

    private suspend fun pollMetrics() {
        while (true) {
            delay(METRICS_INTERVAL_MS)
            metrics.sample()
        }
    }

    private class Content(val project: Project, val options: RenderOptions)

    private data class LoadedComposition(val project: Project, val identity: JsonElement)

    private companion object {
        const val TAG = "PreviewController"
        const val PLAYING_INTERVAL_MS = 33L
        const val METRICS_INTERVAL_MS = 1_000L
    }
}

data class RendererFailure(val renderer: Renderer, val what: String, val resume: Boolean, val offersSwitch: Boolean)
