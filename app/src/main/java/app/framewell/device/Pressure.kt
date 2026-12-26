package app.framewell.device

import app.framewell.device.pressure.PressureInput
import kotlinx.serialization.Serializable

@Serializable
enum class PressureLevel { Nominal, Warn, Reduce, Pause }

@Serializable
enum class EstimateConfidence { None, Low, Medium, High }

@Serializable
enum class PressureSignal { Thermal, Memory, Cpu, Battery, Gpu, Npu }

@Serializable
data class UnavailableSignal(val signal: PressureSignal, val reason: String)

@Serializable
data class Pressure(
    val score: Float,
    val level: PressureLevel,
    val minutesToFailure: Float?,
    val previewScale: Float,
    val timeToFailureConfidence: EstimateConfidence = EstimateConfidence.None,
    val reason: PressureSignal? = null,
    val unavailable: List<UnavailableSignal> = emptyList(),
) {
    companion object {
        val Unmeasured = Pressure(score = 0f, level = PressureLevel.Nominal, minutesToFailure = null, previewScale = 1f)
    }
}

data class PressureSample(val atMs: Long, val input: PressureInput, val pressure: Pressure)
