package app.framewell.render.visual

import app.framewell.model.ColorGrade

internal class LiftGammaGain(
    val lift: FloatArray,
    val gamma: FloatArray,
    val gain: FloatArray,
) {
    companion object {
        fun of(lift: List<Float>, gamma: List<Float>, gain: List<Float>): LiftGammaGain = LiftGammaGain(
            lift = channels(lift, "lift"),
            gamma = channels(gamma, "gamma"),
            gain = channels(gain, "gain"),
        )

        private fun channels(values: List<Float>, name: String): FloatArray {
            require(values.size == 3) { "Grade $name needs three channels" }
            return values.toFloatArray()
        }
    }
}

internal class GradeSettings(
    val auto: LiftGammaGain?,
    val manual: LiftGammaGain,
    val saturation: Float,
    val hueRadians: Float,
    val lightness: Float,
    val lut: CubeLut?,
    val lutIntensity: Float,
    val curve: CurveTable?,
) {
    companion object {
        fun from(
            color: ColorGrade,
            lut: CubeLut?,
            lutIntensity: Float,
            curve: CurveTable?,
        ): GradeSettings = GradeSettings(
            auto = color.auto?.let { LiftGammaGain.of(it.lift, it.gamma, it.gain) },
            manual = LiftGammaGain.of(color.lift, color.gamma, color.gain),
            saturation = color.saturation,
            hueRadians = Math.toRadians(color.hueDegrees.toDouble()).toFloat(),
            lightness = color.lightness,
            lut = lut,
            lutIntensity = lutIntensity.coerceIn(0f, 1f),
            curve = curve,
        )

        fun identity(): GradeSettings = from(ColorGrade(), lut = null, lutIntensity = 1f, curve = null)
    }
}
