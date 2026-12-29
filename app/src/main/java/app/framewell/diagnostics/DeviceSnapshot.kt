package app.framewell.diagnostics

import android.app.ActivityManager
import android.app.Application
import android.content.pm.ApplicationInfo
import android.os.Build
import android.os.PowerManager
import app.framewell.device.installedVersionName
import kotlinx.serialization.Serializable

@Serializable
internal data class DeviceSnapshot(
    val version: String,
    val debuggable: Boolean,
    val manufacturer: String,
    val model: String,
    val apiLevel: Int,
    val availableMemoryBytes: Long,
    val totalMemoryBytes: Long,
    val lowMemory: Boolean,
    val thermalStatus: Int,
)

internal fun deviceSnapshot(application: Application): DeviceSnapshot {
    val memory = ActivityManager.MemoryInfo()
    application.getSystemService(ActivityManager::class.java).getMemoryInfo(memory)
    return DeviceSnapshot(
        version = installedVersionName(application),
        debuggable = (application.applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE) != 0,
        manufacturer = Build.MANUFACTURER,
        model = Build.MODEL,
        apiLevel = Build.VERSION.SDK_INT,
        availableMemoryBytes = memory.availMem,
        totalMemoryBytes = memory.totalMem,
        lowMemory = memory.lowMemory,
        thermalStatus = application.getSystemService(PowerManager::class.java).currentThermalStatus,
    )
}
