package app.framewell.color.autocorrect

import kotlin.math.ceil
import kotlin.math.min
import kotlin.math.roundToInt

internal class LumaHistogram private constructor(private val counts: IntArray, val total: Int) {
    fun percentile(fraction: Float): Float {
        check(total > 0) { "A percentile needs at least one pixel" }
        val target = ceil(fraction * total).toInt().coerceIn(1, total)
        var bin = 0
        var cumulative = counts[0]
        while (cumulative < target) {
            bin++
            cumulative += counts[bin]
        }
        return bin.toFloat() / LAST_BIN
    }

    fun median(): Float = percentile(MEDIAN)

    companion object {
        private const val BINS = 256
        private const val LAST_BIN = 255
        private const val MEDIAN = 0.5f

        fun balanced(frames: List<IntArray>, balance: WhiteBalance): LumaHistogram {
            val counts = IntArray(BINS)
            var total = 0
            for (frame in frames) {
                for (pixel in frame) {
                    counts[binOf(pixel, balance)]++
                }
                total += frame.size
            }
            return LumaHistogram(counts, total)
        }

        private fun binOf(pixel: Int, balance: WhiteBalance): Int {
            val red = min(1f, Argb.red(pixel) / 255f * balance.red)
            val green = min(1f, Argb.green(pixel) / 255f * balance.green)
            val blue = min(1f, Argb.blue(pixel) / 255f * balance.blue)
            return (Luma.of(red, green, blue) * LAST_BIN).roundToInt().coerceIn(0, LAST_BIN)
        }
    }
}
