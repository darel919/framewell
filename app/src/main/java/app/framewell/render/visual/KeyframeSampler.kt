package app.framewell.render.visual

import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.model.Keyframe
import app.framewell.render.effects.builtin.BuiltInEffects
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

    companion object {
        private val keyframeableIds: Set<String> by lazy {
            BuiltInEffects.registry().keyframeableParameters().mapTo(hashSetOf()) { it.id }
        }

        fun sampleParameter(
            parameterId: String,
            keyframes: List<Keyframe>,
            timeUs: Long,
            default: Float,
            evaluate: (List<Keyframe>, Long, Float) -> Float = { keys, time, fallback ->
                KeyframeSampler(keys).sample(time, fallback)
            },
        ): Float {
            val keyframeable = parameterId in keyframeableIds && keyframes.isNotEmpty()
            return if (keyframeable) evaluate(keyframes, timeUs, default) else default
        }
    }
}
