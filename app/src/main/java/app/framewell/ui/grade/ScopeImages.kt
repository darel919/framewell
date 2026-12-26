package app.framewell.ui.grade

import android.graphics.Bitmap
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import app.framewell.render.scopes.Scopes
import app.framewell.render.scopes.ScopeLayout
import kotlin.math.min
import kotlin.math.sqrt

private const val MAX_ALPHA = 255
private const val ALPHA_GAIN = 24f
private const val WAVEFORM_RGB = 0x22DD66
private const val LUMINANCE_RGB = 0x66D9FF
private const val VECTOR_RGB = 0xDDAA22
private val PARADE_RGB = intArrayOf(0xFF5A5A, 0x5AFF5A, 0x5A9BFF)
private const val DISPLAY = ScopeLayout.DISPLAY
private const val PLANE = ScopeLayout.PLANE

internal class ScopeBitmaps(
    val waveform: ImageBitmap,
    val luminance: ImageBitmap,
    val parade: ImageBitmap,
    val vectorscope: ImageBitmap,
)

internal object ScopeImages {
    fun render(scopes: Scopes): ScopeBitmaps = ScopeBitmaps(
        waveform = panels(scopes.waveform, intArrayOf(WAVEFORM_RGB)),
        luminance = panels(scopes.luminance, intArrayOf(LUMINANCE_RGB)),
        parade = panels(scopes.parade, PARADE_RGB),
        vectorscope = panels(scopes.vectorscope, intArrayOf(VECTOR_RGB)),
    )

    private fun panels(counts: IntArray, rgbs: IntArray): ImageBitmap {
        val width = DISPLAY * rgbs.size
        val pixels = IntArray(width * DISPLAY)
        rgbs.forEachIndexed { panel, rgb ->
            fillPanel(pixels, width, panel * DISPLAY, counts, panel * PLANE, rgb)
        }
        return Bitmap.createBitmap(pixels, width, DISPLAY, Bitmap.Config.ARGB_8888).asImageBitmap()
    }

    private fun fillPanel(pixels: IntArray, stride: Int, left: Int, counts: IntArray, offset: Int, rgb: Int) {
        for (x in 0 until DISPLAY) {
            for (y in 0 until DISPLAY) {
                val count = counts.getOrElse(offset + x * DISPLAY + y) { 0 }
                val alpha = min(MAX_ALPHA, (sqrt(count.toFloat()) * ALPHA_GAIN).toInt())
                pixels[(DISPLAY - 1 - y) * stride + left + x] = (alpha shl 24) or rgb
            }
        }
    }
}
