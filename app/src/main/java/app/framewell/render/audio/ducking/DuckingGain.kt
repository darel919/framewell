package app.framewell.render.audio.ducking

import java.util.concurrent.CompletableFuture
import kotlin.math.floor

private const val MICROS_PER_SECOND = 1_000_000L
private const val UNITY = 1f

internal class DuckingGain(
    private val curve: CompletableFuture<FloatArray>,
    private val originUs: Long,
    private val awaitCurve: Boolean,
    private val windowUs: Long = DuckingWindow.current.windowUs,
) {
    fun apply(samples: FloatArray, frameCount: Int, firstFrame: Long, sampleRate: Int) {
        if (!awaitCurve && (!curve.isDone || curve.isCompletedExceptionally)) return
        val gains = curve.join()
        for (frame in 0 until frameCount) {
            val timeUs = originUs + (firstFrame + frame) * MICROS_PER_SECOND / sampleRate
            val gain = gainAt(gains, timeUs)
            samples[frame * 2] *= gain
            samples[frame * 2 + 1] *= gain
        }
    }

    private fun gainAt(gains: FloatArray, timeUs: Long): Float {
        val position = timeUs.toDouble() / windowUs
        val index = floor(position).toInt()
        if (index < 0 || index >= gains.size) return UNITY
        val next = minOf(index + 1, gains.size - 1)
        val fraction = (position - index).toFloat()
        return gains[index] + (gains[next] - gains[index]) * fraction
    }
}
