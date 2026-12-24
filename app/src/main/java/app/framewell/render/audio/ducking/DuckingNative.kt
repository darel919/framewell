package app.framewell.render.audio.ducking

import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.model.Ducking
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.float
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal object DuckingNative {
    fun gains(sourceDb: FloatArray, ducking: Ducking): FloatArray {
        val request = buildJsonObject {
            put("type", "ducking")
            put("sourceDb", JsonArray(sourceDb.map { JsonPrimitive(it) }))
            put("windowMs", DuckingWindow.MS)
            put("ducking", CoreJson.format.encodeToJsonElement(Ducking.serializer(), ducking))
        }
        return CoreJson.unwrap(NativeCore.call(request.toString())).jsonArray
            .map { it.jsonPrimitive.float }
            .toFloatArray()
    }
}
