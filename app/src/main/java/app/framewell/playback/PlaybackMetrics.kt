package app.framewell.playback

import androidx.media3.exoplayer.analytics.AnalyticsListener
import androidx.media3.exoplayer.video.VideoFrameMetadataListener
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

internal class PlaybackMetrics {
    private val framesRendered = AtomicInteger()
    private val framesDropped = AtomicInteger()
    private val fps = MutableStateFlow(0f)
    private val dropping = MutableStateFlow(false)

    val realtimeFps: StateFlow<Float> = fps.asStateFlow()
    val droppingFrames: StateFlow<Boolean> = dropping.asStateFlow()

    val frameListener = VideoFrameMetadataListener { _, _, _, _ -> framesRendered.incrementAndGet() }

    val analyticsListener: AnalyticsListener = object : AnalyticsListener {
        override fun onDroppedVideoFrames(eventTime: AnalyticsListener.EventTime, droppedFrames: Int, elapsedMs: Long) {
            framesDropped.addAndGet(droppedFrames)
        }
    }

    fun sample() {
        fps.value = framesRendered.getAndSet(0).toFloat()
        dropping.value = framesDropped.getAndSet(0) > 0
    }
}
