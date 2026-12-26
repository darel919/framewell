package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.model.Rate
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.nullable

@Serializable
internal data class OutputExpectation(
    val rate: Rate,
    val durationUs: Long,
    val frames: Long,
    val hasAudio: Boolean,
    val raster: OutputSize?,
    val hdr: Boolean,
    val mime: String? = null,
)

internal class OutputTimeline(
    val videoUs: LongArray,
    val audioUs: LongArray,
    val audioSampleRate: Int,
    val audioChannels: Int,
    val raster: OutputSize,
    val colour: ColourTags,
    val mime: String? = null,
    val bitDepth: Int? = null,
)

@Serializable
private class TimelineFacts(
    val audioSampleRate: Int,
    val audioChannels: Int,
    val raster: OutputSize,
    val colour: ColourTags,
    val mime: String? = null,
    val bitDepth: Int? = null,
)

@Serializable
private class IntegrityRequest(val expectation: OutputExpectation, val timeline: TimelineFacts)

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
    @SerialName("colour")
    data class Colour(val issue: ColourIssue) : IntegrityIssue

    @Serializable
    @SerialName("encoding")
    data class Encoding(val expected: Int, val found: Int?) : IntegrityIssue

    @Serializable
    @SerialName("codec")
    data object Codec : IntegrityIssue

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

internal object OutputIntegrity {
    fun firstIssue(expectation: OutputExpectation, timeline: OutputTimeline): IntegrityIssue? {
        val facts = TimelineFacts(
            timeline.audioSampleRate, timeline.audioChannels, timeline.raster, timeline.colour, timeline.mime, timeline.bitDepth,
        )
        val request = IntegrityRequest(expectation, facts)
        val json = CoreJson.format.encodeToString(IntegrityRequest.serializer(), request)
        val response = ExportCore.firstOutputIssue(json, timeline.videoUs, timeline.audioUs)
        return CoreJson.format.decodeFromJsonElement(IntegrityIssue.serializer().nullable, CoreJson.unwrap(response))
    }
}
