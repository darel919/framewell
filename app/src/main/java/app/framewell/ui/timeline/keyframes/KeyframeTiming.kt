package app.framewell.ui.timeline.keyframes

import app.framewell.model.Keyframe
import kotlin.math.abs
import kotlin.math.roundToLong

private const val MICROS_PER_SECOND = 1_000_000L

internal fun frameDurationUs(fpsNum: Int, fpsDen: Int): Long =
    (MICROS_PER_SECOND * fpsDen.coerceAtLeast(1) / fpsNum.coerceAtLeast(1)).coerceAtLeast(1L)

internal class TimeScale(private val widthPx: Float, rangeUs: Long) {
    private val durationUs = rangeUs.coerceAtLeast(1L)

    val pxPerSecond: Float
        get() = widthPx * MICROS_PER_SECOND / durationUs

    fun xOf(timeUs: Long): Float = (timeUs.toDouble() / durationUs * widthPx).toFloat()

    fun timeOf(x: Float): Long {
        if (widthPx <= 0f) return 0L
        val fraction = (x.coerceIn(0f, widthPx) / widthPx).toDouble()
        return (fraction * durationUs).roundToLong()
    }
}

internal fun List<Keyframe>.indexNear(timeUs: Long, toleranceUs: Long): Int? =
    indexOfFirst { abs(it.timeUs - timeUs) <= toleranceUs }.takeIf { it >= 0 }

internal fun List<Keyframe>.previousIndex(timeUs: Long, toleranceUs: Long): Int? =
    indexOfLast { it.timeUs < timeUs - toleranceUs }.takeIf { it >= 0 }

internal fun List<Keyframe>.nextIndex(timeUs: Long, toleranceUs: Long): Int? =
    indexOfFirst { it.timeUs > timeUs + toleranceUs }.takeIf { it >= 0 }

internal fun List<Keyframe>.nearestIndex(scale: TimeScale, x: Float, slopPx: Float): Int? {
    var best: Int? = null
    var bestDistance = slopPx
    forEachIndexed { index, key ->
        val distance = abs(scale.xOf(key.timeUs) - x)
        if (distance <= bestDistance) {
            best = index
            bestDistance = distance
        }
    }
    return best
}

internal fun List<Keyframe>.draggedTime(index: Int, rawUs: Long, durationUs: Long, frameUs: Long): Long {
    val snapped = (rawUs.coerceAtLeast(0L) + frameUs / 2) / frameUs * frameUs
    val low = getOrNull(index - 1)?.let { it.timeUs + frameUs } ?: 0L
    val high = getOrNull(index + 1)?.let { it.timeUs - frameUs } ?: durationUs
    return if (low > high) this[index].timeUs else snapped.coerceIn(low, high)
}
