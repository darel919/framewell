package app.framewell.device.recording

import java.nio.ShortBuffer
import kotlin.math.abs
import kotlin.math.log10
import kotlin.math.sqrt

internal data class LevelReading(val levelDb: Float, val clipping: Boolean)

internal class LevelMeter {
    private var clipUntilMs = 0L

    fun observe(samples: ShortBuffer, count: Int, nowMs: Long): LevelReading {
        var sumSquares = 0.0
        var clipped = false
        for (index in 0 until count) {
            val value = samples.get(index).toInt()
            sumSquares += value.toDouble() * value
            if (abs(value) >= CLIP_THRESHOLD) clipped = true
        }
        if (clipped) clipUntilMs = nowMs + CLIP_HOLD_MS
        return LevelReading(levelDb(sumSquares, count), nowMs < clipUntilMs)
    }

    private fun levelDb(sumSquares: Double, count: Int): Float {
        if (count == 0) return SILENCE_DB
        val rms = sqrt(sumSquares / count) / FULL_SCALE
        return if (rms <= 0.0) SILENCE_DB else (20.0 * log10(rms)).toFloat().coerceAtLeast(SILENCE_DB)
    }

    companion object {
        const val SILENCE_DB = -120f
        private const val FULL_SCALE = 32_768.0
        private const val CLIP_THRESHOLD = 32_000
        private const val CLIP_HOLD_MS = 1_000L
    }
}
