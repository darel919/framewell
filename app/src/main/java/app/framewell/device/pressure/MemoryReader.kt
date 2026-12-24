package app.framewell.device.pressure

import android.app.ActivityManager
import android.content.Context

internal class MemoryReader(context: Context) {
    private val activityManager = context.getSystemService(ActivityManager::class.java)

    fun read(): MemoryReading {
        val info = ActivityManager.MemoryInfo()
        activityManager.getMemoryInfo(info)
        return MemoryReading(
            availableFraction = info.availMem.toFloat() / info.totalMem.coerceAtLeast(1L).toFloat(),
            lowMemory = info.lowMemory,
        )
    }
}

internal data class MemoryReading(val availableFraction: Float, val lowMemory: Boolean)
