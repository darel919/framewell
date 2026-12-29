package app.framewell.export

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonPrimitive

internal class DeliveryTarget(val wire: JsonObject) {
    val mime: String get() = wire.getValue("mime").jsonPrimitive.content
    val androidProfile: Int get() = wire.getValue("androidProfile").jsonPrimitive.int
    val hdr: Boolean get() = wire.getValue("depth").jsonPrimitive.int > 8
}
