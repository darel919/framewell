package app.framewell.device.pressure

import app.framewell.engine.askCore
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal object GpuFrameShare {
    fun read(timelineFps: Float, frameGpuNanos: Long?): Int? {
        val data = askCore("device", "gpuShare") {
            put("frameGpuNs", frameGpuNanos)
            put("timelineFps", timelineFps)
        }
        return data.jsonPrimitive.intOrNull
    }
}
