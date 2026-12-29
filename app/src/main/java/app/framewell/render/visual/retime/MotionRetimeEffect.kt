package app.framewell.render.visual.retime

import android.content.Context
import androidx.media3.effect.GlEffect
import app.framewell.model.Rate
import androidx.media3.effect.GlShaderProgram

internal class MotionRetimeEffect(
    private val frameRate: Rate,
    private val startUs: Long,
    private val endUs: Long,
) : GlEffect {
    override fun toGlShaderProgram(context: Context, useHdr: Boolean): GlShaderProgram =
        MotionRetimeShaderProgram(frameRate, startUs, endUs)
}
