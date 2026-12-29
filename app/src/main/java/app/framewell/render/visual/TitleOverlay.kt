package app.framewell.render.visual

import androidx.media3.common.Effect
import androidx.media3.effect.BitmapOverlay
import androidx.media3.effect.OverlayEffect
import app.framewell.model.TextStyle
import app.framewell.render.RenderContext

internal object TitleOverlay {
    fun effect(style: TextStyle, context: RenderContext): Effect {
        val bitmap = TextBitmapRenderer.render(style, context.output.width, context.output.height, context.output.overlayScale)
        return OverlayEffect(listOf(BitmapOverlay.createStaticBitmapOverlay(bitmap)))
    }
}
