package app.framewell.render.effects

internal data class EffectParameter(
    val id: String,
    val label: String,
    val range: ClosedFloatingPointRange<Float>,
    val step: Float,
    val default: Float,
    val keyframeable: Boolean = false,
)
