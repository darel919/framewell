package app.framewell.render.visual

import android.content.Context
import androidx.media3.effect.GlEffect
import androidx.media3.effect.GlShaderProgram

internal class ClipVisualEffect(private val settings: VisualSettings) : GlEffect {
    override fun toGlShaderProgram(context: Context, useHdr: Boolean): GlShaderProgram =
        ClipVisualShaderProgram(settings, useHdr, context)
}
