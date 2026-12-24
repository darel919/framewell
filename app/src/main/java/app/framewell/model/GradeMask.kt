package app.framewell.model

import kotlinx.serialization.Serializable

@Serializable
enum class MaskShape { rectangle, ellipse }

@Serializable
data class GradeMask(
    val shape: MaskShape = MaskShape.rectangle,
    val centerX: Float = 0.5f,
    val centerY: Float = 0.5f,
    val width: Float = 0.5f,
    val height: Float = 0.5f,
    val rotation: Float = 0f,
    val feather: Float = 0f,
    val invert: Boolean = false,
)
