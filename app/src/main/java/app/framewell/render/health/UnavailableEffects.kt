package app.framewell.render.health

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal fun unavailableEffects(
    clip: Clip,
    fallbackActive: Boolean,
    adjustmentLayersAbove: List<Clip> = emptyList(),
): List<String> {
    val reply = askCore("playback", "unavailableEffects") {
        put("clip", clipJson(clip))
        put("fallbackActive", fallbackActive)
        put("adjustmentLayersAbove", JsonArray(adjustmentLayersAbove.map(::clipJson)))
    }
    return reply.jsonArray.map { it.jsonPrimitive.content }
}

private fun clipJson(clip: Clip): JsonElement = CoreJson.format.encodeToJsonElement(Clip.serializer(), clip)
