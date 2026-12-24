package app.framewell.audio.analysis

import kotlin.math.pow

private const val DECIBEL_DIVISOR = 20f

data class SilenceSettings(
    val thresholdDb: Float,
    val minSilenceUs: Long,
    val paddingUs: Long,
) {
    companion object {
        val DEFAULT = SilenceSettings(thresholdDb = -40f, minSilenceUs = 500_000L, paddingUs = 100_000L)
    }
}

fun detectSilences(envelope: AudioEnvelope, settings: SilenceSettings): List<TimeRange> {
    val threshold = 10f.pow(settings.thresholdDb / DECIBEL_DIVISOR)
    val values = envelope.values
    val ranges = mutableListOf<TimeRange>()
    var frame = 0
    while (frame < values.size) {
        val end = silentRunEnd(values, frame, threshold)
        if (end > frame) silenceRange(envelope, frame, end, settings)?.let(ranges::add)
        frame = maxOf(end, frame + 1)
    }
    return ranges
}

private fun silentRunEnd(values: FloatArray, from: Int, threshold: Float): Int {
    var end = from
    while (end < values.size && values[end] < threshold) end++
    return end
}

private fun silenceRange(
    envelope: AudioEnvelope,
    fromFrame: Int,
    toFrame: Int,
    settings: SilenceSettings,
): TimeRange? {
    val startUs = envelope.startUs + fromFrame * envelope.hopUs
    val endUs = minOf(envelope.endUs, envelope.startUs + toFrame * envelope.hopUs)
    if (endUs - startUs < settings.minSilenceUs) return null
    val trimmedStart = if (startUs > envelope.startUs) startUs + settings.paddingUs else startUs
    val trimmedEnd = if (endUs < envelope.endUs) endUs - settings.paddingUs else endUs
    return if (trimmedEnd > trimmedStart) TimeRange(trimmedStart, trimmedEnd) else null
}
