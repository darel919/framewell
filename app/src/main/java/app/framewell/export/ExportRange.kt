package app.framewell.export

import app.framewell.model.Rate

data class ExportRange(val startUs: Long, val endUs: Long) {
    val durationUs: Long get() = endUs - startUs

    fun snappedTo(rate: Rate, sequenceDurationUs: Long): ExportRange = ExportRange(
        startUs = rate.timeUs(rate.indexAtOrAfter(startUs)),
        endUs = minOf(rate.timeUs(rate.indexAtOrAfter(endUs)), sequenceDurationUs),
    )

    companion object {
        fun wholeOf(durationUs: Long): ExportRange = ExportRange(0L, durationUs)
    }
}
