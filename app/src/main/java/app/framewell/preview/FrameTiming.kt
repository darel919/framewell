package app.framewell.preview

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

@Serializable
data class FrameTiming(
    val realtimeFps: Float?,
    val droppedFrames: Int,
) {
    val dropping: Boolean get() = droppedFrames > 0

    fun belowTimeline(timelineFps: Float): Boolean = askCore("playback", "belowTimeline") {
        put("realtimeFps", realtimeFps)
        put("timelineFps", timelineFps)
    }.jsonPrimitive.boolean
}

fun measureFrameTiming(frameTimesMs: List<Long>, previewFps: Float): FrameTiming {
    val data = askCore("playback", "frameTiming") {
        put("frameTimesMs", JsonArray(frameTimesMs.map { JsonPrimitive(it) }))
        put("previewFps", previewFps)
    }
    return CoreJson.format.decodeFromJsonElement(FrameTiming.serializer(), data)
}
