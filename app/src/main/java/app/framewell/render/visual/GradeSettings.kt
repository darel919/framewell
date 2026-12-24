package app.framewell.render.visual

import app.framewell.model.ColorGrade

internal class GradeSettings(
    val lift: FloatArray,
    val gamma: FloatArray,
    val gain: FloatArray,
    val saturation: Float,
    val hueRadians: Float,
    val lightness: Float,
    val lut: CubeLut?,
    val curve: CurveTable?,
) {
    companion object {
        fun from(color: ColorGrade, lut: CubeLut?, curve: CurveTable?): GradeSettings = GradeSettings(
            lift = channels(color.lift, "lift"),
            gamma = channels(color.gamma, "gamma"),
            gain = channels(color.gain, "gain"),
            saturation = color.saturation,
            hueRadians = Math.toRadians(color.hueDegrees.toDouble()).toFloat(),
            lightness = color.lightness,
            lut = lut,
            curve = curve,
        )

        fun identity(): GradeSettings = from(ColorGrade(), lut = null, curve = null)

        private fun channels(values: List<Float>, name: String): FloatArray {
            require(values.size == 3) { "Grade $name needs three channels" }
            return values.toFloatArray()
        }
    }
}
