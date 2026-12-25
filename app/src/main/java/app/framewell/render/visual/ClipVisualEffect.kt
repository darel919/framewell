package app.framewell.render.visual

import android.content.Context
import androidx.media3.effect.GlEffect
import androidx.media3.effect.GlShaderProgram
import app.framewell.render.health.EffectHealth

internal class ClipVisualEffect(private val settings: VisualSettings, private val health: EffectHealth) : GlEffect {
    override fun toGlShaderProgram(context: Context, useHdr: Boolean): GlShaderProgram =
        ClipVisualShaderProgram(settings, health)
}
