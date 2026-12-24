package app.framewell.playback

import androidx.media3.common.PlaybackParameters
import app.framewell.model.Clip
import app.framewell.render.timeline.SourceSelection

private const val MICROS_PER_MILLI = 1_000L

internal class PlaybackTimeline(
    private val startsUs: LongArray,
    private val rates: List<PlaybackParameters>,
) {
    fun indexAt(timeUs: Long): Int {
        var low = 0
        var high = startsUs.lastIndex
        while (low < high) {
            val middle = (low + high + 1) / 2
            if (startsUs[middle] <= timeUs) low = middle else high = middle - 1
        }
        return low
    }

    fun offsetMs(index: Int, timeUs: Long): Long {
        val elapsedUs = (timeUs - startsUs[index]).coerceAtLeast(0L)
        return (elapsedUs * rateAt(index).speed.toDouble() / MICROS_PER_MILLI).toLong()
    }

    fun projectUs(index: Int, positionMs: Long): Long =
        startsUs[index] + (positionMs * MICROS_PER_MILLI / rateAt(index).speed.toDouble()).toLong()

    fun rateAt(index: Int): PlaybackParameters = rates[index]
}

internal fun playbackRate(clip: Clip): PlaybackParameters {
    val speed = SourceSelection.playbackSpeed(clip)
    return PlaybackParameters(speed, if (clip.preservePitch) 1f else speed)
}
