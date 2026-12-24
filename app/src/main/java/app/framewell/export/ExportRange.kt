package app.framewell.export

data class ExportRange(val startUs: Long, val endUs: Long) {
    val durationUs: Long get() = endUs - startUs

    fun snappedTo(fps: Int, sequenceDurationUs: Long): ExportRange = ExportRange(
        startUs = frameStartUs(startUs, fps),
        endUs = minOf(frameStartUs(endUs, fps), sequenceDurationUs),
    )

    companion object {
        fun wholeOf(durationUs: Long): ExportRange = ExportRange(0L, durationUs)
    }
}

private const val MICROS_PER_SECOND = 1_000_000L

private fun frameStartUs(timeUs: Long, fps: Int): Long {
    val frame = (timeUs * fps + MICROS_PER_SECOND - 1) / MICROS_PER_SECOND
    return frame * MICROS_PER_SECOND / fps
}
