package app.framewell.device.pressure

import android.os.Process
import android.os.SystemClock
import app.framewell.engine.askCore
import kotlinx.serialization.json.float
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class CpuLoadMeter {
    private var lastCpuMs = Process.getElapsedCpuTime()
    private var lastWallMs = SystemClock.elapsedRealtime()

    fun sample(): Float {
        val cpuMs = Process.getElapsedCpuTime()
        val wallMs = SystemClock.elapsedRealtime()
        val share = askCore("device", "cpuShare") {
            put("previousCpuMs", lastCpuMs)
            put("cpuMs", cpuMs)
            put("previousWallMs", lastWallMs)
            put("wallMs", wallMs)
            put("cores", Runtime.getRuntime().availableProcessors())
        }.jsonPrimitive.float
        lastCpuMs = cpuMs
        lastWallMs = wallMs
        return share
    }
}
