package app.framewell.audio.analysis

data class TimeRange(val startUs: Long, val endUs: Long) {
    val durationUs: Long get() = endUs - startUs
}
