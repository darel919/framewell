package app.framewell.playback

import android.os.SystemClock
import androidx.media3.exoplayer.video.VideoFrameMetadataListener
import app.framewell.preview.FrameTiming
import app.framewell.preview.measureFrameTiming
import java.util.concurrent.ConcurrentLinkedQueue
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

internal class PlaybackMetrics {
    private val renderedAtMs = ConcurrentLinkedQueue<Long>()
    private val timing = MutableStateFlow(IDLE)
    private var previewFps = DEFAULT_PREVIEW_FPS
    private var lastSampledAtMs: Long? = null

    val frameTiming: StateFlow<FrameTiming> = timing.asStateFlow()

    val frameListener = VideoFrameMetadataListener { _, _, _, _ -> rendered() }

    fun rendered() {
        renderedAtMs.add(SystemClock.elapsedRealtime())
    }

    fun setPreviewFrameRate(fps: Float) {
        if (fps > 0f) previewFps = fps
    }

    fun sample() {
        val batch = generateSequence { renderedAtMs.poll() }.toList()
        val window = listOfNotNull(lastSampledAtMs) + batch
        lastSampledAtMs = batch.lastOrNull() ?: lastSampledAtMs
        timing.value = measureFrameTiming(window, previewFps)
    }

    fun idle() {
        renderedAtMs.clear()
        lastSampledAtMs = null
        timing.value = IDLE
    }

    private companion object {
        const val DEFAULT_PREVIEW_FPS = 30f
        val IDLE = FrameTiming(realtimeFps = null, droppedFrames = 0)
    }
}
