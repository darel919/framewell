package app.framewell.audio.analysis

import app.framewell.engine.CoreJson
import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonClassDiscriminator

@OptIn(ExperimentalSerializationApi::class)
@Serializable
@JsonClassDiscriminator("status")
sealed interface SyncResult {
    @Serializable @SerialName("aligned")
    data class Aligned(val shiftUs: Long, val confidence: Float) : SyncResult

    @Serializable @SerialName("refused")
    data class Refused(val reason: SyncRefusal) : SyncResult
}

@Serializable
enum class SyncRefusal {
    @SerialName("silent") Silent,
    @SerialName("noOverlap") NoOverlap,
    @SerialName("noMatch") NoMatch,
    @SerialName("ambiguous") Ambiguous,
}

@Serializable
private data class SyncRequest(val reference: EnvelopeHeader, val target: EnvelopeHeader, val maxLagUs: Long)

fun estimateSync(
    reference: AudioEnvelope,
    target: AudioEnvelope,
    maxLagUs: Long,
    checkpoint: () -> Unit = {},
): SyncResult {
    checkpoint()
    val request = CoreJson.format.encodeToString(
        SyncRequest.serializer(),
        SyncRequest(reference.header(), target.header(), maxLagUs),
    )
    val data = CoreJson.unwrap(AudioAnalysisNative.estimateSync(reference.values, target.values, request))
    return CoreJson.format.decodeFromJsonElement(SyncResult.serializer(), data)
}
