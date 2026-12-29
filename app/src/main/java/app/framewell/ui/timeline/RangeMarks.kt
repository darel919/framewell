package app.framewell.ui.timeline

import app.framewell.audio.analysis.TimeRange

data class RangeMarks(val inUs: Long? = null, val outUs: Long? = null) {
    fun withIn(timeUs: Long): RangeMarks = RangeMarks(timeUs, outUs?.takeIf { it > timeUs })

    fun withOut(timeUs: Long): RangeMarks = RangeMarks(inUs?.takeIf { it < timeUs }, timeUs)

    fun span(): TimeRange? {
        val start = inUs ?: return null
        val end = outUs ?: return null
        return if (start < end) TimeRange(start, end) else null
    }
}
