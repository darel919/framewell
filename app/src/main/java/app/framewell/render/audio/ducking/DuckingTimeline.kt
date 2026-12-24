package app.framewell.render.audio.ducking

internal data class TimedSource(
    val uri: String,
    val identity: String,
    val startUs: Long,
    val endUs: Long,
    val sourceInUs: Long,
    val speed: Float,
)

internal object DuckingTimeline {
    fun sourceDb(sources: List<TimedSource>, envelopes: List<FloatArray>, durationUs: Long): FloatArray {
        val decibels = FloatArray(windowsCovering(durationUs)) { DuckingWindow.SILENCE_DB }
        sources.forEachIndexed { index, source -> fill(decibels, source, envelopes[index]) }
        return decibels
    }

    private fun fill(decibels: FloatArray, source: TimedSource, envelope: FloatArray) {
        val first = windowsCovering(source.startUs)
        val last = minOf(windowsCovering(source.endUs), decibels.size)
        for (window in first until last) {
            val envelopeIndex = sourceUs(window, source) / DuckingWindow.US
            if (envelopeIndex >= 0 && envelopeIndex < envelope.size) {
                decibels[window] = envelope[envelopeIndex.toInt()]
            }
        }
    }

    private fun sourceUs(window: Int, source: TimedSource): Long {
        val timelineOffsetUs = window * DuckingWindow.US - source.startUs
        return source.sourceInUs + (timelineOffsetUs * source.speed.toDouble()).toLong()
    }

    private fun windowsCovering(timeUs: Long): Int = ((timeUs + DuckingWindow.US - 1) / DuckingWindow.US).toInt()
}
