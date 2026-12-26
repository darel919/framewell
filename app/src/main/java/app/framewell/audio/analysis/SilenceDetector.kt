package app.framewell.audio.analysis

import app.framewell.engine.CoreJson
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer

@Serializable
data class SilenceSettings(
    val thresholdDb: Float,
    val minSilenceUs: Long,
    val paddingUs: Long,
) {
    companion object {
        val DEFAULT = SilenceSettings(thresholdDb = -40f, minSilenceUs = 500_000L, paddingUs = 100_000L)
    }
}

@Serializable
private data class SilenceRequest(val envelope: EnvelopeHeader, val settings: SilenceSettings)

fun detectSilences(envelope: AudioEnvelope, settings: SilenceSettings): List<TimeRange> {
    val request = CoreJson.format.encodeToString(SilenceRequest.serializer(), SilenceRequest(envelope.header(), settings))
    val data = CoreJson.unwrap(AudioAnalysisNative.detectSilences(envelope.values, request))
    return CoreJson.format.decodeFromJsonElement(ListSerializer(TimeRange.serializer()), data)
}
