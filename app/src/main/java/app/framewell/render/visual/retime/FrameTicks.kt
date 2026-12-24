package app.framewell.render.visual.retime

private const val MICROS_PER_SECOND = 1_000_000L

internal class FrameTicks(private val frameRate: Int) {
    fun timeUs(index: Long): Long = index * MICROS_PER_SECOND / frameRate

    fun indexAtOrAfter(timeUs: Long): Long = (timeUs * frameRate + MICROS_PER_SECOND - 1) / MICROS_PER_SECOND
}
