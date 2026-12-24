package app.framewell.device.pressure

import kotlinx.serialization.Serializable

@Serializable
data class PressureInput(
    val thermalStatus: Int,
    val thermalHeadroom: Float?,
    val cpuLoad: Float,
    val memAvailableFraction: Float,
    val lowMemory: Boolean,
    val batteryDrainPctPerHour: Float,
    val batteryPct: Float,
    val charging: Boolean,
)
