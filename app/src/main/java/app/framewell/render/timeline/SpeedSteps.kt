package app.framewell.render.timeline

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.put

@Serializable
internal data class SpeedStep(
    val startUs: Long,
    val endUs: Long,
    val sourceOffsetUs: Long,
    val speed: Float,
    val pitch: Float,
)

internal object SpeedSteps {
    fun of(clip: Clip, startUs: Long, endUs: Long): List<SpeedStep> {
        val reply = askCore("reference", "speedSteps") {
            put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), clip))
            put("startUs", startUs)
            put("endUs", endUs)
        }
        return CoreJson.format.decodeFromJsonElement(ListSerializer(SpeedStep.serializer()), reply)
    }
}
