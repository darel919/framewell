package app.framewell.render.visual

import app.framewell.model.GradeMask
import app.framewell.model.MaskShape
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.sin
import kotlin.math.sqrt

private const val MIN_FEATHER = 0.0001f

internal fun GradeMask.textureCenterY(): Float = 1f - centerY

internal fun GradeMask.rotationRadians(): Float = Math.toRadians(rotation.toDouble()).toFloat()

internal fun gradeMaskCoverage(mask: GradeMask, u: Float, v: Float, aspect: Float): Float {
    val offsetX = (u - mask.centerX) * aspect
    val offsetY = v - mask.textureCenterY()
    val angle = mask.rotationRadians()
    val localX = cos(angle) * offsetX + sin(angle) * offsetY
    val localY = -sin(angle) * offsetX + cos(angle) * offsetY
    val scaledX = abs(localX) / (mask.width * 0.5f * aspect)
    val scaledY = abs(localY) / (mask.height * 0.5f)
    val shape = if (mask.shape == MaskShape.ellipse) {
        sqrt(scaledX * scaledX + scaledY * scaledY)
    } else {
        max(scaledX, scaledY)
    }
    val band = max(mask.feather, MIN_FEATHER) * 0.5f
    val coverage = 1f - smoothstep(1f - band, 1f + band, shape)
    return if (mask.invert) 1f - coverage else coverage
}

private fun smoothstep(edge0: Float, edge1: Float, x: Float): Float {
    val t = ((x - edge0) / (edge1 - edge0)).coerceIn(0f, 1f)
    return t * t * (3f - 2f * t)
}
