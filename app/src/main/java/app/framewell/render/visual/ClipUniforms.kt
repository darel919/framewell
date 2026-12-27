package app.framewell.render.visual

import androidx.media3.common.util.GlProgram
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.SourceProfile
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.nullable

@Serializable
internal data class InputTransform(
    val r0: Float,
    val sigma: Float,
    val beta: Float,
    val gamma: Float,
    val delta: Float,
    val codeThreshold: Float,
    val shoulderStart: Float,
    val rows: List<List<Float>>,
) {
    companion object {
        fun of(profile: SourceProfile): InputTransform? {
            val reply = askCore("color", "inputTransform") {
                put("profile", CoreJson.format.encodeToJsonElement(SourceProfile.serializer(), profile))
            }
            return CoreJson.format.decodeFromJsonElement(serializer().nullable, reply)
        }
    }
}

internal fun GlProgram.bindConversionLut(input: InputStage, lut: CubeLut?) {
    val converting = input == InputStage.conversionLut && lut != null
    setFloatUniform("uInputLut", if (converting) ENABLED else DISABLED)
}

internal fun GlProgram.bindInputTransform(transform: InputTransform?) {
    setFloatUniform("uLogEnabled", if (transform == null) 0f else 1f)
    val curve = transform?.run { floatArrayOf(gamma, delta, beta, codeThreshold) } ?: FloatArray(4)
    setFloatsUniform("uLogCurve", curve)
    val toe = transform?.run { floatArrayOf(sigma, r0, shoulderStart) } ?: FloatArray(3)
    setFloatsUniform("uLogToe", toe)
    listOf("uLogRed", "uLogGreen", "uLogBlue").forEachIndexed { index, name ->
        setFloatsUniform(name, transform?.rows?.get(index)?.toFloatArray() ?: FloatArray(3))
    }
}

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

internal fun GlProgram.bindGrade(grade: GradeSettings, lut: CubeLut? = grade.lut) {
    bindAutoCorrection(grade.auto)
    setFloatsUniform("uLift", grade.manual.lift)
    setFloatsUniform("uGamma", grade.manual.gamma)
    setFloatsUniform("uGain", grade.manual.gain)
    setFloatUniform("uSaturation", grade.saturation)
    setFloatUniform("uHue", grade.hueRadians)
    setFloatUniform("uLightness", grade.lightness)
    setFloatUniform("uCurveEnabled", if (grade.curve == null) DISABLED else ENABLED)
    setFloatUniform("uLutMix", if (lut == null) DISABLED else grade.lutIntensity)
    setFloatUniform("uLutSize", (lut?.size ?: 1).toFloat())
    setFloatUniform("uLutColumns", (lut?.columns ?: 1).toFloat())
    setFloatUniform("uLutWidth", (lut?.texels?.width ?: 1).toFloat())
    setFloatUniform("uLutHeight", (lut?.texels?.height ?: 1).toFloat())
    setFloatUniform("uLutBankCapacity", (lut?.bankCapacity ?: 0).toFloat())
    setFloatsUniform("uLutBankHeights", FloatArray(4) { index ->
        (lut?.pages?.getOrNull(index + 1)?.height ?: 1).toFloat()
    })
    setFloatsUniform("uLutDomainMin", lut?.domainMin ?: FloatArray(3))
    setFloatsUniform("uLutDomainMax", lut?.domainMax ?: floatArrayOf(1f, 1f, 1f))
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

internal fun GlProgram.bindTransitions(incoming: TransitionPlan, outgoing: TransitionPlan, clipTimeUs: Long) {
    setFloatUniform("uTransitionMode", incoming.mode)
    setFloatUniform("uTransitionProgress", incoming.progressAt(clipTimeUs))
    setFloatUniform("uTransitionOutMode", outgoing.mode)
    setFloatUniform("uTransitionOutProgress", outgoing.progressAt(clipTimeUs))
}
