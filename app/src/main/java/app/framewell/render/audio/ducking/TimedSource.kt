package app.framewell.render.audio.ducking

import kotlinx.serialization.json.JsonArray

internal data class TimedSource(
    val uri: String,
    val identity: String,
    val startUs: Long,
    val endUs: Long,
    val sourceInUs: Long,
    val speed: Float,
    val speedKeys: JsonArray?,
)
