package app.framewell.playback

import android.content.Context
import android.os.SystemClock
import android.util.Log
import androidx.media3.common.C
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import app.framewell.media.SurfaceDecoderQuirk
import app.framewell.model.Project
import app.framewell.preview.FrameTiming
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

class PreviewController(context: Context, private val onFailure: (Throwable) -> Unit) {
    private val appContext = context.applicationContext
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val metrics = PlaybackMetrics()
    private val positionState = MutableStateFlow(0L)
    private val playingState = MutableStateFlow(false)
    private var content: Content? = null
    private var pendingUpdate: Job? = null
    private val fallbackState = MutableStateFlow(false)
    private var failedLayered = false
    private var bufferingSinceMs: Long? = null
    private var engine: PreviewEngine = compositionEngine(layered = false)
    private val playerState = MutableStateFlow(engine.player)

    val activePlayer: StateFlow<Player> = playerState.asStateFlow()
    val player: Player get() = playerState.value
    val positionUs: StateFlow<Long> = positionState.asStateFlow()
    val playing: StateFlow<Boolean> = playingState.asStateFlow()
    val simplified: StateFlow<Boolean> = fallbackState.asStateFlow()
    val frameTiming: StateFlow<FrameTiming> = metrics.frameTiming

    init {
        attach(engine.player)
        scope.launch { samplePosition() }
        scope.launch { sampleMetrics() }
    }

    fun update(project: Project, options: RenderOptions) {
        pendingUpdate?.cancel()
        val missing = GradeAssets.uncached(project)
        if (missing.isEmpty()) {
            apply(Content(project, options))
        } else {
            pendingUpdate = scope.launch {
                GradeAssets.preload(missing)
                apply(Content(project, options))
            }
        }
    }

    private fun apply(next: Content) {
        val previous = content
        content = next
        val resumeAt = engine.positionUs()
        val resume = player.playWhenReady
        val layered = CompositionPreviewEngine.needsLayering(next.project)
        selectEngine(next.project, previous?.project, layered)
        reload(resumeAt, resume)
    }

    private fun selectEngine(project: Project, previous: Project?, layered: Boolean) {
        if (layered && SurfaceDecoderQuirk.affectsDefaultDecoder) {
            if (!fallbackState.value) useFallbackEngine(layered = true)
            return
        }
        val retry = fallbackState.value && (layered != failedLayered || (!layered && project != previous))
        if (retry || !engine.supports(project)) {
            fallbackState.value = false
            replaceEngine(compositionEngine(layered))
        }
    }

    private fun useFallbackEngine(layered: Boolean) {
        fallbackState.value = true
        failedLayered = layered
        replaceEngine(FallbackPreviewEngine(appContext, metrics, onFailure))
    }

    fun setPreviewFrameRate(fps: Float) = metrics.setPreviewFrameRate(fps)

    fun seekTo(timeUs: Long) {
        if (content != null) engine.seekTo(timeUs)
        positionState.value = timeUs
    }

    fun play() {
        if (isAtEnd()) seekTo(0L)
        player.play()
    }

    fun pause() {
        player.pause()
    }

    fun release() {
        engine.release()
        scope.cancel()
    }

    private fun isAtEnd(): Boolean =
        player.duration != C.TIME_UNSET && player.currentPosition >= player.duration - END_TOLERANCE_MS

    private fun reload(positionUs: Long, resume: Boolean) {
        val current = content ?: return
        try {
            engine.load(current.project, current.options, positionUs)
            player.playWhenReady = resume
        } catch (error: RuntimeException) {
            if (fallbackState.value) {
                onFailure(error)
            } else {
                switchToFallback(error)
            }
        }
    }

    private fun compositionEngine(layered: Boolean): PreviewEngine =
        CompositionPreviewEngine(appContext, metrics, ::onCompositionFailure, layered)

    private fun onCompositionFailure(error: PlaybackException) {
        if (!fallbackState.value) switchToFallback(error)
    }

    private fun switchToFallback(cause: Throwable) {
        Log.w(TAG, "Composition preview failed, using the fallback engine", cause)
        val resumeAt = engine.positionUs()
        val resume = player.playWhenReady
        useFallbackEngine(content?.let { CompositionPreviewEngine.needsLayering(it.project) } ?: false)
        reload(resumeAt, resume)
    }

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
                positionState.value = engine.positionUs()
            }
        }
    }

    private suspend fun pollPosition() {
        while (true) {
            positionState.value = engine.positionUs()
            checkForStall()
            delay(PLAYING_INTERVAL_MS)
        }
    }

    private fun checkForStall() {
        val waiting = !fallbackState.value && player.playWhenReady && player.playbackState == Player.STATE_BUFFERING
        if (!waiting) {
            bufferingSinceMs = null
            return
        }
        val since = bufferingSinceMs ?: SystemClock.elapsedRealtime().also { bufferingSinceMs = it }
        if (SystemClock.elapsedRealtime() - since >= STALL_LIMIT_MS) {
            bufferingSinceMs = null
            switchToFallback(IllegalStateException("Preview stalled while buffering"))
        }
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

    private companion object {
        const val TAG = "PreviewController"
        const val END_TOLERANCE_MS = 50L
        const val PLAYING_INTERVAL_MS = 33L
        const val METRICS_INTERVAL_MS = 1_000L
        const val STALL_LIMIT_MS = 6_000L
    }
}
