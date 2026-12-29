package app.framewell.device

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put

internal inline fun <reified Input, reified Output> deviceCall(op: String, input: Input): Output {
    val fields = CoreJson.format.encodeToJsonElement(input).jsonObject
    val data = askCore("device", op) { fields.forEach { (key, value) -> put(key, value) } }
    return CoreJson.format.decodeFromJsonElement<Output>(data)
}
