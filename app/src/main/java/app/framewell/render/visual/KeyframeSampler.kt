package app.framewell.render.visual

import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.model.Keyframe
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.float
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class KeyframeSampler(keys: List<Keyframe>) {
    private val keysElement: JsonElement =
        CoreJson.format.encodeToJsonElement(ListSerializer(Keyframe.serializer()), keys)

    fun sample(clipTimeUs: Long, default: Float): Float {
        val request = buildJsonObject {
            put("type", "keyframe")
            put("keys", keysElement)
            put("timeUs", clipTimeUs)
            put("default", default)
        }
        return CoreJson.unwrap(NativeCore.call(request.toString())).jsonPrimitive.float
    }
}
