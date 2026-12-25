package app.framewell.playback

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

@Serializable
internal data class EngineSituation(
    val layered: Boolean,
    val decoderAffected: Boolean,
    val fallbackActive: Boolean,
    val failedLayered: Boolean,
    val projectChanged: Boolean,
    val engineSupports: Boolean,
)

@Serializable
internal enum class EngineStep {
    @SerialName("fallbackLayered") FallbackLayered,
    @SerialName("replaceComposition") ReplaceComposition,
    @SerialName("keep") Keep,
}

@Serializable
internal data class StallStep(val sinceMs: Long? = null, val stalled: Boolean = false)

internal fun engineStep(situation: EngineSituation): EngineStep = CoreJson.format.decodeFromJsonElement(
    EngineStep.serializer(),
    askCore("playback", "engineStep") {
        put("situation", CoreJson.format.encodeToJsonElement(EngineSituation.serializer(), situation))
    },
)

internal fun stallStep(waiting: Boolean, sinceMs: Long?, nowMs: Long): StallStep = CoreJson.format.decodeFromJsonElement(
    StallStep.serializer(),
    askCore("playback", "stallStep") {
        put("waiting", waiting)
        put("sinceMs", sinceMs)
        put("nowMs", nowMs)
    },
)

internal fun isAtEnd(positionMs: Long, durationMs: Long?): Boolean = askCore("playback", "isAtEnd") {
    put("positionMs", positionMs)
    put("durationMs", durationMs)
}.jsonPrimitive.boolean
