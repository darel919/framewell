package app.framewell.device.pressure

import android.os.Process
import android.os.SystemClock

internal class CpuLoadMeter {
    private val cores = Runtime.getRuntime().availableProcessors().coerceAtLeast(1)
    private var lastCpuMs = Process.getElapsedCpuTime()
    private var lastWallMs = SystemClock.elapsedRealtime()

    fun sample(): Float {
        val cpuMs = Process.getElapsedCpuTime()
        val wallMs = SystemClock.elapsedRealtime()
        val cpuDelta = cpuMs - lastCpuMs
        val wallDelta = wallMs - lastWallMs
        lastCpuMs = cpuMs
        lastWallMs = wallMs
        if (wallDelta <= 0L) return 0f
        return (cpuDelta.toFloat() / (wallDelta * cores).toFloat()).coerceIn(0f, 1f)
    }
}
