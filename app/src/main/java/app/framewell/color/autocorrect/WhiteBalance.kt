package app.framewell.color.autocorrect

import kotlin.math.max

internal data class WhiteBalance(val red: Float, val green: Float, val blue: Float) {
    val channels: List<Float> get() = listOf(red, green, blue)

    companion object {
        val NEUTRAL = WhiteBalance(1f, 1f, 1f)
    }
}

internal object GrayWorld {
    private const val CHANNELS = 3
    private const val MIDTONE_MIN = 0.1f
    private const val MIDTONE_MAX = 0.9f
    private const val MIN_MIDTONE_SHARE = 0.02
    private const val MAX_GAIN = 1.5f
    private const val MIN_MEAN = 1e-3

    fun estimate(frames: List<IntArray>): WhiteBalance {
        val sums = DoubleArray(CHANNELS)
        var count = 0
        var pixels = 0
        for (frame in frames) {
            pixels += frame.size
            for (pixel in frame) {
                val red = Argb.red(pixel) / 255f
                val green = Argb.green(pixel) / 255f
                val blue = Argb.blue(pixel) / 255f
                if (Luma.of(red, green, blue) in MIDTONE_MIN..MIDTONE_MAX) {
                    sums[0] += red
                    sums[1] += green
                    sums[2] += blue
                    count++
                }
            }
        }
        if (count == 0 || count < pixels * MIN_MIDTONE_SHARE) return WhiteBalance.NEUTRAL
        val samples = count.toDouble()
        return balanceOf(DoubleArray(CHANNELS) { sums[it] / samples })
    }

    private fun balanceOf(means: DoubleArray): WhiteBalance {
        val average = means.average()
        return WhiteBalance(
            red = gainOf(average, means[0]),
            green = gainOf(average, means[1]),
            blue = gainOf(average, means[2]),
        )
    }

    private fun gainOf(average: Double, mean: Double): Float =
        (average / max(mean, MIN_MEAN)).toFloat().coerceIn(1f / MAX_GAIN, MAX_GAIN)
}
