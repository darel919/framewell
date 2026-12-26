package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.put

@Serializable
internal data class SequenceFacts(val durationUs: Long, val hasAudio: Boolean)

@Serializable
internal enum class ExportProblem {
    @SerialName("presetUnavailable") PresetUnavailable,
    @SerialName("timelineEmpty") TimelineEmpty,
    @SerialName("rangeInvalid") RangeInvalid,
    @SerialName("noAudio") NoAudio,
    @SerialName("targetUnresolved") TargetUnresolved,
}

internal fun timelineFacts(project: Project): SequenceFacts = CoreJson.format.decodeFromJsonElement(
    SequenceFacts.serializer(),
    askCore("export", "timelineFacts") { putProject(project) },
)

internal fun admissionProblem(
    presetAvailable: Boolean,
    timeline: SequenceFacts,
    audioOnly: Boolean,
    range: ExportRange,
    target: DeliveryTarget?,
): ExportProblem? {
    val reply = askCore("export", "admission") {
        put("presetAvailable", presetAvailable)
        put("timeline", CoreJson.format.encodeToJsonElement(SequenceFacts.serializer(), timeline))
        put("audioOnly", audioOnly)
        put("range", CoreJson.format.encodeToJsonElement(ExportRange.serializer(), range))
        put("target", target?.wire ?: JsonNull)
    }
    return if (reply is JsonNull) null else CoreJson.format.decodeFromJsonElement(ExportProblem.serializer(), reply)
}
