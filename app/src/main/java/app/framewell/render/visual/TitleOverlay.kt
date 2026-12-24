package app.framewell.render.visual

import androidx.media3.common.Effect
import androidx.media3.effect.BitmapOverlay
import androidx.media3.effect.OverlayEffect
import app.framewell.model.TextStyle
import app.framewell.render.RenderContext

internal object TitleOverlay {
    fun effect(style: TextStyle, context: RenderContext): Effect {
        val scale = context.output.height.toFloat() / context.project.height.coerceAtLeast(1)
        val bitmap = TextBitmapRenderer.render(style, context.output, scale)
        return OverlayEffect(listOf(BitmapOverlay.createStaticBitmapOverlay(bitmap)))
    }
}
