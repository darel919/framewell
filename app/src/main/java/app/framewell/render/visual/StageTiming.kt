package app.framewell.render.visual

internal data class TimeSpan(val startUs: Long, val endUs: Long) {
    operator fun contains(timeUs: Long): Boolean = timeUs >= startUs && timeUs < endUs
}

internal class StageTiming(
    private val originUs: Long,
    private val clipStartUs: Long,
    private val activeSpan: TimeSpan?,
) {
    fun clipTimeUs(ptsUs: Long): Long = ptsUs + originUs - clipStartUs

    fun activeFactor(ptsUs: Long): Float {
        val span = activeSpan ?: return 1f
        return if (ptsUs + originUs in span) 1f else 0f
    }
}
