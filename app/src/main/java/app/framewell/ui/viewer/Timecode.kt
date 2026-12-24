package app.framewell.ui.viewer

import kotlin.math.ceil
import kotlin.math.roundToLong

private const val MICROS_PER_SECOND = 1_000_000.0

fun formatTimecode(timeUs: Long, fps: Float): String {
    val rate = fps.toDouble().coerceAtLeast(1.0)
    val frames = (timeUs.coerceAtLeast(0L) * rate / MICROS_PER_SECOND).roundToLong()
    val framesPerSecond = ceil(rate).toLong()
    val seconds = frames / framesPerSecond
    return listOf(seconds / 3600, seconds / 60 % 60, seconds % 60, frames % framesPerSecond)
        .joinToString(":") { padTwo(it) }
}

fun snapToFrameUs(timeUs: Long, fps: Float): Long {
    val rate = fps.toDouble().coerceAtLeast(1.0)
    return ((timeUs * rate / MICROS_PER_SECOND).roundToLong() * MICROS_PER_SECOND / rate).roundToLong()
}

fun formatClock(timeUs: Long): String {
    val tenths = (timeUs.coerceAtLeast(0L) + 50_000L) / 100_000L
    return "${tenths / 600}:${padTwo(tenths / 10 % 60)}.${tenths % 10}"
}

fun formatFps(fps: Float): String =
    if (fps % 1f == 0f) fps.toInt().toString() else "%.2f".format(java.util.Locale.ROOT, fps)

private fun padTwo(value: Long): String = value.toString().padStart(2, '0')
