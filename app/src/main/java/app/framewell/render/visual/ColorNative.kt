package app.framewell.render.visual

import android.util.Base64
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.engine.askCore
import java.nio.ByteBuffer
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.float
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class Texels(val width: Int, val height: Int, val rgba8: ByteBuffer, val rgba16f: ByteBuffer) {
    val byteSize: Int get() = rgba8.capacity() + rgba16f.capacity()
}

internal object ColorNative {
    const val CURVE_SAMPLES = 256

    fun curve(points: List<List<Float>>): FloatArray {
        val values = reply("curve") { put("points", pointsJson(points)) }.jsonArray
            .map { it.jsonPrimitive.float }
            .toFloatArray()
        require(values.size == CURVE_SAMPLES) { "Curve returned ${values.size} samples" }
        return values
    }

    fun curveTexels(points: List<List<Float>>): Texels {
        val texels = decodeTexels("curveTexels") { put("points", pointsJson(points)) }
        require(texels.width == CURVE_SAMPLES && texels.height == 1) {
            "Curve texture is ${texels.width}x${texels.height}"
        }
        return texels
    }

    fun cubeLut(text: String, limit: Int? = null): CubeLut {
        val data = askCore("color", "lutAtlas") {
            put("text", text)
            limit?.let { put("limit", it) }
        }
        val pages = data.jsonObject["pages"]?.jsonArray?.map(::texelsOf) ?: listOf(texelsOf(data))
        val size = data.jsonObject.getValue("size").jsonPrimitive.int
        val columns = data.jsonObject.getValue("columns").jsonPrimitive.int
        val bankCapacity = data.jsonObject["bankCapacity"]?.jsonPrimitive?.int ?: 0
        require(pages.isNotEmpty() && pages.size <= 5)
        if (columns > 0) {
            val rows = (size + columns - 1) / columns
            val texels = pages.single()
            require(texels.width == columns * size && texels.height == rows * size) {
                "Cube LUT atlas is ${texels.width}x${texels.height} for size $size"
            }
        }
        val domainMin = data.jsonObject.getValue("domainMin").jsonArray
        val domainMax = data.jsonObject.getValue("domainMax").jsonArray
        return CubeLut(
            pages,
            size,
            columns,
            bankCapacity,
            domainMin.map { it.jsonPrimitive.float }.toFloatArray(),
            domainMax.map { it.jsonPrimitive.float }.toFloatArray(),
        )
    }

    private fun decodeTexels(type: String, fields: JsonObjectBuilder.() -> Unit): Texels =
        texelsOf(reply(type, fields))

    private fun texelsOf(element: JsonElement): Texels {
        val data = element.jsonObject
        return Texels(
            width = data.getValue("width").jsonPrimitive.int,
            height = data.getValue("height").jsonPrimitive.int,
            rgba8 = directBytes(data.getValue("rgba8").jsonPrimitive.content),
            rgba16f = directBytes(data.getValue("rgba16f").jsonPrimitive.content),
        )
    }

    private fun reply(type: String, fields: JsonObjectBuilder.() -> Unit): JsonElement {
        val request = buildJsonObject {
            put("type", type)
            fields()
        }
        return CoreJson.unwrap(NativeCore.call(request.toString()))
    }

    private fun pointsJson(points: List<List<Float>>): JsonArray =
        JsonArray(points.map { point -> JsonArray(point.map(::JsonPrimitive)) })

    private fun directBytes(encoded: String): ByteBuffer {
        val bytes = Base64.decode(encoded, Base64.NO_WRAP)
        val buffer = ByteBuffer.allocateDirect(bytes.size)
        buffer.put(bytes)
        buffer.rewind()
        return buffer
    }
}
