package app.framewell.ui.grade

import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.ln
import kotlin.math.sin

internal const val WHEEL_STRENGTH = 0.5f
private const val MIN_CHANNEL = 1e-4f
private const val CHANNELS = 3
private const val TWO_THIRDS = 2f / 3f
private val ANGLES = FloatArray(CHANNELS) { it * 2f * Math.PI.toFloat() / CHANNELS }
private val COS = FloatArray(CHANNELS) { cos(ANGLES[it]) }
private val SIN = FloatArray(CHANNELS) { sin(ANGLES[it]) }

internal data class WheelTint(val master: Float, val x: Float, val y: Float) {
    companion object {
        val Neutral = WheelTint(0f, 0f, 0f)
    }
}

internal fun additiveTint(values: List<Float>): WheelTint {
    val master = values.average().toFloat()
    return tintOf(master, FloatArray(CHANNELS) { values[it] - master })
}

internal fun additiveValues(tint: WheelTint): List<Float> {
    val offsets = offsetsOf(tint)
    return List(CHANNELS) { tint.master + offsets[it] }
}

internal fun multiplicativeTint(values: List<Float>): WheelTint {
    val logs = FloatArray(CHANNELS) { ln(values[it].coerceAtLeast(MIN_CHANNEL)) }
    val master = logs.average().toFloat()
    return tintOf(master, FloatArray(CHANNELS) { logs[it] - master })
}

internal fun multiplicativeValues(tint: WheelTint): List<Float> {
    val offsets = offsetsOf(tint)
    return List(CHANNELS) { exp(tint.master + offsets[it]) }
}

private fun tintOf(master: Float, offsets: FloatArray): WheelTint {
    var x = 0f
    var y = 0f
    for (channel in 0 until CHANNELS) {
        x += offsets[channel] * COS[channel]
        y += offsets[channel] * SIN[channel]
    }
    return WheelTint(master, x * TWO_THIRDS / WHEEL_STRENGTH, y * TWO_THIRDS / WHEEL_STRENGTH)
}

private fun offsetsOf(tint: WheelTint): FloatArray =
    FloatArray(CHANNELS) { WHEEL_STRENGTH * (tint.x * COS[it] + tint.y * SIN[it]) }
