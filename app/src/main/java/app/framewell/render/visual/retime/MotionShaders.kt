package app.framewell.render.visual.retime

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.Serializable

@Serializable
internal data class MotionShaders(
    val copy: String,
    val luma: String,
    val search: String,
    val median: String,
    val warp: String,
)

internal fun motionShaders(): MotionShaders = CoreJson.format.decodeFromJsonElement(
    MotionShaders.serializer(),
    askCore("render", "motionShaders") {},
)
