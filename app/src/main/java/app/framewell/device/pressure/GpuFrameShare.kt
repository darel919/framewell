package app.framewell.device.pressure

import app.framewell.device.Reading
import app.framewell.engine.askCore
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal object GpuFrameShare {
    fun read(timelineFps: Float): Reading<Int>? {
        val data = askCore("device", "gpuShare") { put("timelineFps", timelineFps) }
        return (data as? JsonObject)?.let { toReading(it) }
    }

    private fun toReading(fields: JsonObject): Reading<Int> =
        fields["available"]?.let { Reading.Available(it.jsonPrimitive.int) }
            ?: Reading.Unavailable(fields.getValue("unavailable").jsonPrimitive.content)
}
