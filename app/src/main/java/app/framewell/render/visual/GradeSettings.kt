package app.framewell.render.visual

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.ColorGrade
import app.framewell.model.LutKind
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

@Serializable
internal data class AutoCorrectionPlan(val lift: List<Float>, val gamma: List<Float>, val gain: List<Float>)

@Serializable
internal data class GradePlan(
    val auto: AutoCorrectionPlan? = null,
    val lift: List<Float>,
    val gamma: List<Float>,
    val gain: List<Float>,
    val saturation: Float,
    val hueRadians: Float,
    val lightness: Float,
    val lutIntensity: Float,
)

internal class LiftGammaGain(val lift: FloatArray, val gamma: FloatArray, val gain: FloatArray)

internal class GradeSettings(
    plan: GradePlan,
    val lut: CubeLut?,
    val curve: CurveTable?,
) {
    val auto: LiftGammaGain? = plan.auto?.let {
        LiftGammaGain(it.lift.toFloatArray(), it.gamma.toFloatArray(), it.gain.toFloatArray())
    }
    val manual = LiftGammaGain(plan.lift.toFloatArray(), plan.gamma.toFloatArray(), plan.gain.toFloatArray())
    val saturation: Float = plan.saturation
    val hueRadians: Float = plan.hueRadians
    val lightness: Float = plan.lightness
    val lutIntensity: Float = plan.lutIntensity

    companion object {
        fun from(
            color: ColorGrade,
            lut: CubeLut?,
            lutKind: LutKind,
            lutIntensity: Float,
            curve: CurveTable?,
        ): GradeSettings = GradeSettings(gradePlan(color, lutKind, lutIntensity), lut, curve)

        fun identity(): GradeSettings =
            from(ColorGrade(), lut = null, lutKind = LutKind.look, lutIntensity = 1f, curve = null)

        private fun gradePlan(color: ColorGrade, lutKind: LutKind, lutIntensity: Float): GradePlan {
            val reply = askCore("render", "gradePlan") {
                put("color", CoreJson.format.encodeToJsonElement(ColorGrade.serializer(), color))
                put("lutKind", CoreJson.format.encodeToJsonElement(LutKind.serializer(), lutKind))
                put("lutIntensity", lutIntensity)
            }
            return CoreJson.format.decodeFromJsonElement(GradePlan.serializer(), reply)
        }
    }
}
