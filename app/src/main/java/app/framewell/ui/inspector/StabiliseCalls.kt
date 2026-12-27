package app.framewell.ui.inspector

import app.framewell.editor.commandList
import app.framewell.engine.Command
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.put

@Serializable
internal data class StabilisePlan(val width: Int, val height: Int, val frames: List<PlannedFrame>)

@Serializable
internal data class PlannedFrame(val timeUs: Long, val sourceUs: Long)

@Serializable
internal data class StabiliseReport(
    val zoom: Float = 1f,
    val meanMotionBefore: Float = 0f,
    val meanMotionAfter: Float = 0f,
    val motionSource: String = "visual",
)

internal fun stabilisePlan(clip: Clip, mediaWidth: Int, mediaHeight: Int): StabilisePlan {
    val reply = askCore("stabilise", "plan") {
        put("clip", clipJson(clip))
        put("mediaWidth", mediaWidth)
        put("mediaHeight", mediaHeight)
    }
    return CoreJson.format.decodeFromJsonElement(StabilisePlan.serializer(), reply)
}

internal fun stabiliseAnalysis(frames: JsonArray, motionTracks: JsonArray): JsonElement =
    askCore("stabilise", "analyse") {
        put("frames", frames)
        put("motionTracks", motionTracks)
    }

internal fun stabiliseReport(analysis: JsonElement): StabiliseReport =
    CoreJson.format.decodeFromJsonElement(StabiliseReport.serializer(), analysis)

internal fun stabiliseCommands(clip: Clip, analysis: JsonElement, outputAspect: Float): List<Command> =
    askCore("stabilise", "apply") {
        put("clip", clipJson(clip))
        put("analysis", analysis)
        put("outputAspect", outputAspect)
    }.commandList()

internal fun stabiliseRemoveCommands(clip: Clip): List<Command> =
    askCore("stabilise", "remove") { put("clip", clipJson(clip)) }.commandList()

private fun clipJson(clip: Clip): JsonElement = CoreJson.format.encodeToJsonElement(Clip.serializer(), clip)
