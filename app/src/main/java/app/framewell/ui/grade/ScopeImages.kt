package app.framewell.ui.grade

import android.graphics.Bitmap
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import app.framewell.render.scopes.ScopeSignal
import app.framewell.render.scopes.Scopes
import kotlin.math.min
import kotlin.math.sqrt

private const val SCOPE_SIZE = 256
private const val MAX_ALPHA = 255
private const val ALPHA_GAIN = 24f
private const val WAVEFORM_RGB = 0x22DD66
private const val VECTOR_RGB = 0xDDAA22
private val PARADE_RGB = intArrayOf(0xFF5A5A, 0x5AFF5A, 0x5A9BFF)

internal class ScopeFrame(
    val signal: ScopeSignal,
    val histogram: IntArray,
    val waveform: ImageBitmap,
    val vectorscope: ImageBitmap,
    val parade: ImageBitmap,
)

internal fun Scopes.toFrame(): ScopeFrame = ScopeFrame(
    signal = signal,
    histogram = histogram,
    waveform = densityImage(waveform, WAVEFORM_RGB),
    vectorscope = densityImage(vectorscope, VECTOR_RGB),
    parade = panelImage(parade, PARADE_RGB),
)

private fun densityImage(counts: Array<IntArray>, rgb: Int): ImageBitmap =
    panelImage(arrayOf(counts), intArrayOf(rgb))

private fun panelImage(panels: Array<Array<IntArray>>, rgbs: IntArray): ImageBitmap {
    val width = SCOPE_SIZE * panels.size
    val pixels = IntArray(width * SCOPE_SIZE)
    panels.forEachIndexed { panel, counts ->
        fillPanel(pixels, width, panel * SCOPE_SIZE, counts, rgbs[panel])
    }
    return Bitmap.createBitmap(pixels, width, SCOPE_SIZE, Bitmap.Config.ARGB_8888).asImageBitmap()
}

private fun fillPanel(pixels: IntArray, stride: Int, left: Int, counts: Array<IntArray>, rgb: Int) {
    for (x in 0 until SCOPE_SIZE) {
        for (y in 0 until SCOPE_SIZE) {
            val alpha = min(MAX_ALPHA, (sqrt(counts[x][y].toFloat()) * ALPHA_GAIN).toInt())
            pixels[(SCOPE_SIZE - 1 - y) * stride + left + x] = (alpha shl 24) or rgb
        }
    }
}
