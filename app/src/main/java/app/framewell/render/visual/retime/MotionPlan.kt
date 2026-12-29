package app.framewell.render.visual.retime

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

@Serializable
internal data class MotionLevel(
    val divisor: Int,
    val step: Float,
    val lumaStride: Float,
    val lumaWidth: Int,
    val lumaHeight: Int,
    val cellsWidth: Int,
    val cellsHeight: Int,
)

@Serializable
private data class MotionPlanReply(val levels: List<MotionLevel>)

internal fun motionLevels(width: Int, height: Int): List<MotionLevel> {
    val reply = askCore("render", "motionPlan") {
        put("width", width)
        put("height", height)
    }
    return CoreJson.format.decodeFromJsonElement(MotionPlanReply.serializer(), reply).levels
}
