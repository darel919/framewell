package app.framewell.render.scopes

import android.graphics.Bitmap
import kotlin.math.max

object ScopeAnalyzer {
    private const val BINS = 256

    fun analyze(frame: Bitmap): Scopes {
        val scopes = Scopes(
            histogram = IntArray(BINS),
            waveform = Array(BINS) { IntArray(BINS) },
            vectorscope = Array(BINS) { IntArray(BINS) },
        )
        val width = frame.width
        val strideX = max(1, width / BINS)
        val strideY = max(1, frame.height / BINS)
        val row = IntArray(width)
        for (y in 0 until frame.height step strideY) {
            frame.getPixels(row, 0, width, 0, y, width, 1)
            for (x in 0 until width step strideX) {
                record(scopes, row[x], column = x * BINS / width)
            }
        }
        return scopes
    }

    private fun record(scopes: Scopes, argb: Int, column: Int) {
        val red = (argb shr 16) and 0xFF
        val green = (argb shr 8) and 0xFF
        val blue = argb and 0xFF
        val luma = (77 * red + 150 * green + 29 * blue) shr 8
        scopes.histogram[luma]++
        scopes.waveform[column][luma]++
        val cb = ((-43 * red - 85 * green + 128 * blue) shr 8) + 128
        val cr = ((128 * red - 107 * green - 21 * blue) shr 8) + 128
        scopes.vectorscope[cb][cr]++
    }
}
