package app.framewell.device.pressure

import app.framewell.device.Pressure
import app.framewell.device.Reading
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put

internal object PressureCore {
    fun evaluate(snapshot: PressureSnapshot): Pressure {
        val request = buildJsonObject {
            put("type", "pressure")
            put("input", wireInput(snapshot))
        }
        val data = CoreJson.unwrap(NativeCore.call(request.toString()))
        return CoreJson.format.decodeFromJsonElement(Pressure.serializer(), data)
    }

    internal fun wireInput(snapshot: PressureSnapshot): JsonObject {
        val fields = CoreJson.format.encodeToJsonElement(PressureInput.serializer(), snapshot.input).jsonObject
        return JsonObject(fields + mapOf(
            "gpu" to snapshot.gpu.toWire(),
            "gpuFrameShare" to snapshot.gpuFrameShare.toWire(),
            "npu" to snapshot.npu.toWire(),
        ))
    }
}

private fun Reading<Float>.toWire(): JsonElement = when (this) {
    is Reading.Available -> buildJsonObject { put("available", value) }
    is Reading.Unavailable -> buildJsonObject { put("unavailable", reason) }
}
