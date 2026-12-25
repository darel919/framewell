package app.framewell.render.effects

internal enum class StageSlot { Geometry, ChromaKey, Grade, Curve, Lut, Mask, Grain, Transition, Opacity, Fade }

internal enum class AlphaMode { Straight, Premultiplied }

internal data class AlphaConvention(val input: AlphaMode, val output: AlphaMode) {
    companion object {
        val clipStage = AlphaConvention(input = AlphaMode.Premultiplied, output = AlphaMode.Straight)
    }
}

internal data class EffectDescription(
    val id: String,
    val version: Int,
    val slot: StageSlot,
    val alpha: AlphaConvention,
    val needsBackdrop: Boolean,
    val needsSecondInput: Boolean,
    val parameters: List<EffectParameter>,
)
