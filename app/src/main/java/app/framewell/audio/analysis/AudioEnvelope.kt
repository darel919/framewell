package app.framewell.audio.analysis

import kotlinx.serialization.Serializable

class AudioEnvelope(
    val startUs: Long,
    val durationUs: Long,
    val hopUs: Long,
    val values: FloatArray,
) {
    val endUs: Long get() = startUs + durationUs
}

@Serializable
internal data class EnvelopeHeader(val startUs: Long, val durationUs: Long, val hopUs: Long)

internal fun AudioEnvelope.header(): EnvelopeHeader = EnvelopeHeader(startUs, durationUs, hopUs)
