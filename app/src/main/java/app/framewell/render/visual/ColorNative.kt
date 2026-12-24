package app.framewell.render.visual

import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.float
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class CubeData(val size: Int, val rgb: FloatArray)

internal object ColorNative {
    const val CURVE_SAMPLES = 256

    fun parseCube(text: String): CubeData {
        val request = buildJsonObject {
            put("type", "parseCube")
            put("text", text)
        }
        val data = CoreJson.unwrap(NativeCore.call(request.toString())).jsonObject
        val size = data.getValue("size").jsonPrimitive.int
        val rgb = data.getValue("rgb").jsonArray.map { it.jsonPrimitive.float }.toFloatArray()
        require(rgb.size == size * size * size * 3) { "Cube LUT holds ${rgb.size} values for size $size" }
        return CubeData(size, rgb)
    }

    fun curve(points: List<List<Float>>): FloatArray {
        val request = buildJsonObject {
            put("type", "curve")
            put("points", JsonArray(points.map { point -> JsonArray(point.map(::JsonPrimitive)) }))
        }
        val values = CoreJson.unwrap(NativeCore.call(request.toString())).jsonArray
            .map { it.jsonPrimitive.float }
            .toFloatArray()
        require(values.size == CURVE_SAMPLES) { "Curve returned ${values.size} samples" }
        return values
    }
}
