package app.framewell.render.visual

import androidx.media3.common.util.GlProgram

private const val MIN_SCALE = 1e-4f
private const val DISABLED = 0f
private const val ENABLED = 1f

internal fun GlProgram.bindGeometry(values: FloatArray, inputWidth: Int, inputHeight: Int, aspect: Float) {
    setFloatsUniform("uInputSize", floatArrayOf(inputWidth.toFloat(), inputHeight.toFloat()))
    setFloatUniform("uOutputAspect", aspect)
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

internal fun GlProgram.bindChromaKey(key: ChromaKeyPlan?) {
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

internal fun GlProgram.bindGradeMask(mask: MaskPlan?) {
    setFloatUniform("uMaskEnabled", if (mask == null) DISABLED else ENABLED)
    if (mask == null) return
    setFloatsUniform("uMaskCenter", mask.center.toFloatArray())
    setFloatsUniform("uMaskSize", mask.size.toFloatArray())
    setFloatUniform("uMaskRotation", mask.rotation)
    setFloatUniform("uMaskFeather", mask.feather)
    setFloatUniform("uMaskEllipse", if (mask.ellipse) ENABLED else DISABLED)
    setFloatUniform("uMaskInvert", if (mask.invert) ENABLED else DISABLED)
}

internal fun GlProgram.bindGrain(grain: GrainPlan?, presentationTimeUs: Long) {
    setFloatUniform("uGrainStrength", grain?.strength ?: DISABLED)
    if (grain == null) return
    setFloatUniform("uGrainPixelsPerTexel", grain.pixelsPerTexel)
    setFloatUniform("uGrainChroma", grain.chroma)
    val layers = GrainFrame.layers(presentationTimeUs)
    val size = GrainFrame.FIELDS_PER_LAYER
    setFloatsUniform("uGrainRed", layers.copyOfRange(0, size))
    setFloatsUniform("uGrainGreen", layers.copyOfRange(size, 2 * size))
    setFloatsUniform("uGrainBlue", layers.copyOfRange(2 * size, 3 * size))
}

internal fun GlProgram.bindTransition(transition: TransitionPlan, clipTimeUs: Long) {
    setFloatUniform("uTransitionMode", transition.mode)
    setFloatUniform("uTransitionProgress", transitionProgress(transition.durationUs, clipTimeUs))
}

private fun transitionProgress(durationUs: Long?, clipTimeUs: Long): Float {
    if (durationUs == null) return 1f
    return (clipTimeUs.toFloat() / durationUs).coerceIn(0f, 1f)
}
