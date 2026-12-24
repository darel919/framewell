package app.framewell.render.visual

import android.util.Base64
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class GrainTiles(val tile: Int, val levels: Int, val channels: Int, val bytes: ByteArray)

internal object GrainNative {
    fun tiles(): GrainTiles {
        val request = buildJsonObject { put("type", "grainAtlas") }
        val data = CoreJson.unwrap(NativeCore.call(request.toString())).jsonObject
        return GrainTiles(
            tile = data.getValue("tile").jsonPrimitive.int,
            levels = data.getValue("levels").jsonPrimitive.int,
            channels = data.getValue("channels").jsonPrimitive.int,
            bytes = Base64.decode(data.getValue("data").jsonPrimitive.content, Base64.NO_WRAP),
        )
    }
}
