package app.framewell.device.pressure

import app.framewell.device.Pressure
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal object PressureCore {
    fun evaluate(input: PressureInput): Pressure {
        val request = buildJsonObject {
            put("type", "pressure")
            put("input", CoreJson.format.encodeToJsonElement(PressureInput.serializer(), input))
        }
        val data = CoreJson.unwrap(NativeCore.call(request.toString()))
        return CoreJson.format.decodeFromJsonElement(Pressure.serializer(), data)
    }
}
