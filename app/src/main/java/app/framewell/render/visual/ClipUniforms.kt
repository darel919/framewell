package app.framewell.render.visual

import androidx.media3.common.util.GlProgram
import app.framewell.model.ChromaKey
import app.framewell.model.Transition
import app.framewell.model.TransitionKind
import app.framewell.render.OutputFormat

private const val MIN_SCALE = 1e-4f
private const val DISABLED = 0f
private const val ENABLED = 1f
private const val NO_TRANSITION = 0f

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
    setFloatsUniform("uLift", grade.lift)
    setFloatsUniform("uGamma", grade.gamma)
    setFloatsUniform("uGain", grade.gain)
    setFloatUniform("uSaturation", grade.saturation)
    setFloatUniform("uHue", grade.hueRadians)
    setFloatUniform("uLightness", grade.lightness)
    setFloatUniform("uCurveEnabled", if (grade.curve == null) DISABLED else ENABLED)
    setFloatUniform("uLutEnabled", if (grade.lut == null) DISABLED else ENABLED)
    setFloatUniform("uLutSize", (grade.lut?.size ?: 1).toFloat())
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
