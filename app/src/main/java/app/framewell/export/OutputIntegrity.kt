package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.model.Rate
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.jsonObject

@Serializable
internal data class OutputExpectation(
    val rate: Rate,
    val durationUs: Long,
    val frames: Long,
    val hasAudio: Boolean,
    val raster: OutputSize?,
    val target: JsonObject?,
    val audioOnly: Boolean,
    val range: ExportRange,
    val route: String,
    val segment: Int? = null,
    val segments: JsonArray = JsonArray(emptyList()),
    val renderDecision: JsonObject? = null,
)

internal class OutputTimeline(
    val videoUs: LongArray,
    val audioUs: LongArray,
    val audioSampleRate: Int,
    val audioChannels: Int,
    val raster: OutputSize,
    val evidence: JsonObject,
)

@Serializable
private class TimelineFacts(
    val audioSampleRate: Int,
    val audioChannels: Int,
    val raster: OutputSize,
    val evidence: JsonObject,
)

@Serializable
private class IntegrityRequest(val expectation: OutputExpectation, val timeline: TimelineFacts, val report: Boolean = true)

@Serializable
internal sealed interface IntegrityIssue {
    @Serializable
    @SerialName("frameCount")
    data class FrameCount(val found: Long, val expected: Long) : IntegrityIssue

    @Serializable
    @SerialName("repeatedFrame")
    data class RepeatedFrame(val atUs: Long) : IntegrityIssue

    @Serializable
    @SerialName("offGridFrame")
    data class OffGridFrame(val atUs: Long, val offsetUs: Long, val frameUs: Long) : IntegrityIssue

    @Serializable
    @SerialName("duration")
    data class Duration(val actualUs: Long, val plannedUs: Long) : IntegrityIssue

    @Serializable
    @SerialName("raster")
    data class Raster(val found: OutputSize, val expected: OutputSize) : IntegrityIssue

    @Serializable
    @SerialName("delivery")
    data class Delivery(val finding: DeliveryFinding, val range: ExportRange? = null, val route: String? = null) : IntegrityIssue

    @Serializable
    @SerialName("audioMissing")
    data object AudioMissing : IntegrityIssue

    @Serializable
    @SerialName("audioChannels")
    data class AudioChannels(val found: Int, val expected: Int) : IntegrityIssue

    @Serializable
    @SerialName("audioStart")
    data class AudioStart(val offsetUs: Long, val limitUs: Long) : IntegrityIssue

    @Serializable
    @SerialName("audioEnd")
    data class AudioEnd(val offsetUs: Long, val limitUs: Long) : IntegrityIssue

    @Serializable
    @SerialName("audioGap")
    data class AudioGap(val atUs: Long, val gapUs: Long) : IntegrityIssue

    @Serializable
    @SerialName("audioOrder")
    data class AudioOrder(val atUs: Long) : IntegrityIssue
}

@Serializable
internal data class DeliveryFinding(
    val field: String,
    val expected: String,
    val observed: String,
    val source: String,
    val reason: String,
)

internal object OutputIntegrity {
    fun report(expectation: OutputExpectation, timeline: OutputTimeline): JsonObject {
        val facts = TimelineFacts(timeline.audioSampleRate, timeline.audioChannels, timeline.raster, timeline.evidence)
        val request = IntegrityRequest(expectation, facts)
        val json = CoreJson.format.encodeToString(IntegrityRequest.serializer(), request)
        val response = ExportCore.firstOutputIssue(json, timeline.videoUs, timeline.audioUs)
        return CoreJson.unwrap(response).jsonObject
    }
}
