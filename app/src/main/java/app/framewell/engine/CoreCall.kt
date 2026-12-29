package app.framewell.engine

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal fun askCore(type: String, op: String, fields: JsonObjectBuilder.() -> Unit): JsonElement {
    val request = buildJsonObject {
        put("type", type)
        put("op", op)
        fields()
    }
    return CoreJson.unwrap(NativeCore.call(request.toString()))
}
