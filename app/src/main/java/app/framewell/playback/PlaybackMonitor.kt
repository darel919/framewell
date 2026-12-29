package app.framewell.playback

import android.os.SystemClock
import androidx.media3.common.Player
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch

internal class PlaybackMonitor(
    scope: CoroutineScope,
    private val playing: MutableStateFlow<Boolean>,
    private val position: MutableStateFlow<Long>,
    private val metrics: PlaybackMetrics,
    private val currentPosition: () -> Long,
    private val waiting: () -> Boolean,
    private val onStall: () -> Unit,
) {
    private var bufferingSinceMs: Long? = null
    private var current: Player? = null

    init {
        scope.launch { playing.collectLatest { samplePosition(it) } }
        scope.launch { playing.collectLatest { sampleMetrics(it) } }
    }

    fun attach(target: Player) {
        bufferingSinceMs = null
        current = target
        target.addListener(object : Player.Listener {
            override fun onPlayWhenReadyChanged(playWhenReady: Boolean, reason: Int) = publish(target)

            override fun onPlaybackStateChanged(playbackState: Int) {
                if (playbackState == Player.STATE_ENDED) target.playWhenReady = false
                publish(target)
            }
        })
    }

    private fun publish(target: Player) {
        if (target === current) playing.value = target.playWhenReady
    }

    private suspend fun samplePosition(active: Boolean) {
        if (!active) {
            bufferingSinceMs = null
            position.value = currentPosition()
            return
        }
        while (true) {
            position.value = currentPosition()
            val step = stallStep(waiting(), bufferingSinceMs, SystemClock.elapsedRealtime())
            bufferingSinceMs = step.sinceMs
            if (step.stalled) onStall()
            delay(PLAYING_INTERVAL_MS)
        }
    }

    private suspend fun sampleMetrics(active: Boolean) {
        if (!active) return metrics.idle()
        while (true) {
            delay(METRICS_INTERVAL_MS)
            metrics.sample()
        }
    }

    private companion object {
        const val PLAYING_INTERVAL_MS = 33L
        const val METRICS_INTERVAL_MS = 1_000L
    }
}
