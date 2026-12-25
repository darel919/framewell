package app.framewell.render.visual

import androidx.media3.common.util.GlProgram
import app.framewell.model.ChromaKey
import app.framewell.model.FilmGrain
import app.framewell.model.GradeMask
import app.framewell.model.MaskShape
import app.framewell.model.Transition
import app.framewell.model.TransitionKind
import app.framewell.render.OutputFormat

private const val MIN_SCALE = 1e-4f
private const val DISABLED = 0f
private const val ENABLED = 1f
private const val NO_TRANSITION = 0f
private const val GRAIN_AMPLITUDE = 0.12f
private const val GRAIN_REFERENCE_HEIGHT = 1080f
private const val MIN_GRAIN_SIZE = 0.01f

internal fun GlProgram.bindGeometry(values: FloatArray, inputWidth: Int, inputHeight: Int, output: OutputFormat) {
    setFloatsUniform("uInputSize", floatArrayOf(inputWidth.toFloat(), inputHeight.toFloat()))
    setFloatUniform("uOutputAspect", output.width.toFloat() / output.height)
    setFloatsUniform("uPosition", floatArrayOf(values[Animatable.X], values[Animatable.Y]))
    setFloatUniform("uScale", values[Animatable.SCALE].coerceAtLeast(MIN_SCALE))
    setFloatUniform("uRotation", Math.toRadians(values[Animatable.ROTATION].toDouble()).toFloat())
    setFloatsUniform(
        "uCrop",
        floatArrayOf(
            values[Animatable.CROP_LEFT],
            values[Animatable.CROP_RIGHT],
            values[Animatable.CROP_BOTTOM],
            values[Animatable.CROP_TOP],
        ),
    )
    setFloatUniform("uOpacity", values[Animatable.OPACITY])
}

internal fun GlProgram.bindChromaKey(key: ChromaKey?) {
    setFloatUniform("uKeyEnabled", if (key == null) DISABLED else ENABLED)
    setFloatsUniform("uKeyColor", key?.color?.toFloatArray() ?: FloatArray(3))
    setFloatsUniform(
        "uKeyParams",
        floatArrayOf(key?.similarity ?: 0f, key?.smoothness ?: 0f, key?.spill ?: 0f),
    )
}

internal fun GlProgram.bindGrade(grade: GradeSettings) {
    bindAutoCorrection(grade.auto)
    setFloatsUniform("uLift", grade.manual.lift)
    setFloatsUniform("uGamma", grade.manual.gamma)
    setFloatsUniform("uGain", grade.manual.gain)
    setFloatUniform("uSaturation", grade.saturation)
    setFloatUniform("uHue", grade.hueRadians)
    setFloatUniform("uLightness", grade.lightness)
    setFloatUniform("uCurveEnabled", if (grade.curve == null) DISABLED else ENABLED)
    setFloatUniform("uLutMix", if (grade.lut == null) DISABLED else grade.lutIntensity)
    setFloatUniform("uLutSize", (grade.lut?.size ?: 1).toFloat())
}

private fun GlProgram.bindAutoCorrection(auto: LiftGammaGain?) {
    setFloatUniform("uAutoEnabled", if (auto == null) DISABLED else ENABLED)
    if (auto == null) return
    setFloatsUniform("uAutoLift", auto.lift)
    setFloatsUniform("uAutoGamma", auto.gamma)
    setFloatsUniform("uAutoGain", auto.gain)
}

internal fun GlProgram.bindGradeMask(mask: GradeMask?) {
    setFloatUniform("uMaskEnabled", if (mask == null) DISABLED else ENABLED)
    if (mask == null) return
    setFloatsUniform("uMaskCenter", floatArrayOf(mask.centerX, mask.textureCenterY()))
    setFloatsUniform("uMaskSize", floatArrayOf(mask.width, mask.height))
    setFloatUniform("uMaskRotation", mask.rotationRadians())
    setFloatUniform("uMaskFeather", mask.feather)
    setFloatUniform("uMaskEllipse", if (mask.shape == MaskShape.ellipse) ENABLED else DISABLED)
    setFloatUniform("uMaskInvert", if (mask.invert) ENABLED else DISABLED)
}

internal fun GlProgram.bindGrain(grain: FilmGrain?, presentationTimeUs: Long, output: OutputFormat) {
    setFloatUniform("uGrainStrength", if (grain == null) DISABLED else grain.amount.coerceIn(0f, 1f) * GRAIN_AMPLITUDE)
    if (grain == null) return
    val pixelsPerTexel = grain.size.coerceAtLeast(MIN_GRAIN_SIZE) * output.height / GRAIN_REFERENCE_HEIGHT
    setFloatUniform("uGrainPixelsPerTexel", pixelsPerTexel)
    setFloatUniform("uGrainChroma", grain.chroma.coerceIn(0f, 1f))
    val layers = GrainFrame.layers(presentationTimeUs)
    val size = GrainFrame.FIELDS_PER_LAYER
    setFloatsUniform("uGrainRed", layers.copyOfRange(0, size))
    setFloatsUniform("uGrainGreen", layers.copyOfRange(size, 2 * size))
    setFloatsUniform("uGrainBlue", layers.copyOfRange(2 * size, 3 * size))
}

internal fun GlProgram.bindTransition(transition: Transition?, clipTimeUs: Long) {
    setFloatUniform("uTransitionMode", transition?.kind?.shaderMode() ?: NO_TRANSITION)
    setFloatUniform("uTransitionProgress", transitionProgress(transition, clipTimeUs))
}

private fun TransitionKind.shaderMode(): Float = when (this) {
    TransitionKind.fadeFromBlack -> 1f
    TransitionKind.crossDissolve -> 2f
    TransitionKind.wipe -> 3f
}

private fun transitionProgress(transition: Transition?, clipTimeUs: Long): Float {
    if (transition == null || transition.durationUs <= 0) return 1f
    return (clipTimeUs.toFloat() / transition.durationUs).coerceIn(0f, 1f)
}
