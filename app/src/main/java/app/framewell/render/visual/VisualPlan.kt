package app.framewell.render.visual

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.HeldValue
import app.framewell.render.timeline.modelJson
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.put

@Serializable
internal enum class InputStage { none, builtIn, conversionLut }

@Serializable
internal data class VisualPlan(
    val aspect: Float,
    val chromaKey: ChromaKeyPlan? = null,
    val mask: MaskPlan? = null,
    val grain: GrainPlan? = null,
    val transition: TransitionPlan = TransitionPlan(),
    val transitionOut: TransitionPlan = TransitionPlan(),
    val grade: Boolean,
    val input: InputStage = InputStage.none,
    val retime: Boolean = false,
    val effectPass: Boolean = true,
    val unavailable: Boolean = false,
)

@Serializable
internal data class ChromaKeyPlan(
    val color: List<Float>,
    val similarity: Float,
    val smoothness: Float,
    val spill: Float,
)

@Serializable
internal data class MaskPlan(
    val center: List<Float>,
    val size: List<Float>,
    val rotation: Float,
    val feather: Float,
    val ellipse: Boolean,
    val invert: Boolean,
)

@Serializable
internal data class GrainPlan(val strength: Float, val pixelsPerTexel: Float, val chroma: Float)

@Serializable
internal data class TransitionPlan(
    val mode: Float = 0f,
    val durationUs: Long? = null,
    val rampFromUs: Long = 0L,
    val rampToUs: Long = 0L,
) {
    fun progressAt(clipTimeUs: Long): Float {
        if (durationUs == null) return 1f
        return ((clipTimeUs - rampFromUs).toFloat() / (rampToUs - rampFromUs)).coerceIn(0f, 1f)
    }
}

internal fun clipVisualPlan(
    clip: Clip,
    outputWidth: Int,
    outputHeight: Int,
    effects: Boolean,
    adjustment: Boolean,
    opaque: Boolean,
    held: List<HeldValue>,
): VisualPlan {
    val reply = askCore("render", "clipVisual") {
        put("clip", modelJson(Clip.serializer(), clip))
        put("outputWidth", outputWidth)
        put("outputHeight", outputHeight)
        put("adjustment", adjustment)
        put("effects", effects)
        put("opaque", opaque)
        put("held", modelJson(ListSerializer(HeldValue.serializer()), held))
    }
    return CoreJson.format.decodeFromJsonElement(VisualPlan.serializer(), reply)
}
