package app.framewell.render.visual

import android.graphics.Bitmap
import androidx.core.graphics.createBitmap
import androidx.media3.common.OverlaySettings
import androidx.media3.effect.BitmapOverlay
import androidx.media3.effect.StaticOverlaySettings
import app.framewell.model.TextStyle
import app.framewell.render.RenderContext
import app.framewell.render.fadeGainAt
import app.framewell.render.timeline.TitleSegment

internal class TimedTextOverlay(
    private val titles: List<TitleSegment>,
    private val context: RenderContext,
) : BitmapOverlay() {
    private val blank = createBitmap(1, 1)
    private val hidden = StaticOverlaySettings.Builder().setAlphaScale(0f).build()
    private val shown = StaticOverlaySettings.Builder().build()
    private var rendered: Pair<TextStyle, Bitmap>? = null

    override fun getBitmap(presentationTimeUs: Long): Bitmap {
        val title = titleAt(presentationTimeUs) ?: return blank
        rendered?.let { (style, bitmap) -> if (style == title.style) return bitmap }
        return render(title.style).also { rendered = title.style to it }
    }

    override fun getOverlaySettings(presentationTimeUs: Long): OverlaySettings {
        val title = titleAt(presentationTimeUs) ?: return hidden
        val clipTimeUs = presentationTimeUs + context.window.startUs - title.clip.startUs
        val alpha = title.clip.fadeGainAt(clipTimeUs)
        return if (alpha >= 1f) shown else StaticOverlaySettings.Builder().setAlphaScale(alpha).build()
    }

    private fun titleAt(presentationTimeUs: Long): TitleSegment? {
        val timeUs = presentationTimeUs + context.window.startUs
        return titles.firstOrNull { timeUs >= it.startUs && timeUs < it.endUs }
    }

    private fun render(style: TextStyle): Bitmap {
        val scale = context.output.height.toFloat() / context.project.height.coerceAtLeast(1)
        return TextBitmapRenderer.render(style, context.output, scale)
    }
}
