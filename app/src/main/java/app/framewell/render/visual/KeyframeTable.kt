package app.framewell.render.visual

import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.model.Keyframe
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.float
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

private const val STEP_US = 8_333L

internal class KeyframeTable(keys: List<Keyframe>, default: Float) {
    private val startUs = keys.first().timeUs
    private val values = series(keys, default, startUs, ((keys.last().timeUs - startUs) / STEP_US).toInt() + 2)

    fun valueAt(clipTimeUs: Long): Float {
        val position = ((clipTimeUs - startUs).toDouble() / STEP_US).coerceIn(0.0, (values.size - 1).toDouble())
        val index = position.toInt()
        val next = minOf(index + 1, values.size - 1)
        return values[index] + (values[next] - values[index]) * (position - index).toFloat()
    }

    private fun series(keys: List<Keyframe>, default: Float, fromUs: Long, count: Int): FloatArray {
        val request = buildJsonObject {
            put("type", "keyframeSeries")
            put("keys", CoreJson.format.encodeToJsonElement(ListSerializer(Keyframe.serializer()), keys))
            put("startUs", fromUs)
            put("stepUs", STEP_US)
            put("count", count)
            put("default", default)
        }
        val result = CoreJson.unwrap(NativeCore.call(request.toString())).jsonArray
        return FloatArray(result.size) { result[it].jsonPrimitive.float }
    }
}
