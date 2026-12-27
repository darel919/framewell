package app.framewell.device.pressure

import app.framewell.device.Reading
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

internal data class PressureSnapshot(
    val input: PressureInput,
    val gpu: Reading<Float>,
    val gpuFrameShare: Reading<Float> = Reading.Unavailable("GPU frame timing is unavailable"),
    val npu: Reading<Float>,
)
