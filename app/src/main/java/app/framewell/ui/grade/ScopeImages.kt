package app.framewell.ui.grade

import android.graphics.Bitmap
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import app.framewell.render.scopes.Scopes
import kotlin.math.min
import kotlin.math.sqrt

private const val SCOPE_SIZE = 256
private const val MAX_ALPHA = 255
private const val ALPHA_GAIN = 24f
private const val WAVEFORM_RGB = 0x22DD66
private const val VECTOR_RGB = 0xDDAA22

internal class ScopeFrame(val histogram: IntArray, val waveform: ImageBitmap, val vectorscope: ImageBitmap)

internal fun Scopes.toFrame(): ScopeFrame = ScopeFrame(
    histogram = histogram,
    waveform = densityImage(waveform, WAVEFORM_RGB),
    vectorscope = densityImage(vectorscope, VECTOR_RGB),
)

private fun densityImage(counts: Array<IntArray>, rgb: Int): ImageBitmap {
    val pixels = IntArray(SCOPE_SIZE * SCOPE_SIZE)
    for (x in 0 until SCOPE_SIZE) {
        for (y in 0 until SCOPE_SIZE) {
            val alpha = min(MAX_ALPHA, (sqrt(counts[x][y].toFloat()) * ALPHA_GAIN).toInt())
            pixels[(SCOPE_SIZE - 1 - y) * SCOPE_SIZE + x] = (alpha shl 24) or rgb
        }
    }
    return Bitmap.createBitmap(pixels, SCOPE_SIZE, SCOPE_SIZE, Bitmap.Config.ARGB_8888).asImageBitmap()
}
