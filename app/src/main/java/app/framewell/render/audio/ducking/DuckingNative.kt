package app.framewell.render.audio.ducking

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Ducking
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.float
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal object DuckingNative {
    fun gains(
        sources: List<TimedSource>,
        envelopes: List<FloatArray>,
        durationUs: Long,
        ducking: Ducking,
    ): FloatArray {
        val reply = askCore("render", "duckingCurve") {
            put("ducking", CoreJson.format.encodeToJsonElement(Ducking.serializer(), ducking))
            put("durationUs", durationUs)
            put("sources", JsonArray(sources.map(::span)))
            put("envelopes", JsonArray(envelopes.map { envelope -> JsonArray(envelope.map(::level)) }))
        }
        return reply.jsonArray.map { it.jsonPrimitive.float }.toFloatArray()
    }

    private fun span(source: TimedSource): JsonElement = buildJsonObject {
        put("startUs", source.startUs)
        put("endUs", source.endUs)
        put("sourceInUs", source.sourceInUs)
        put("speed", source.speed)
        source.speedKeys?.let { put("speedKeys", it) }
    }

    private fun level(decibels: Float): JsonElement = if (decibels.isFinite()) JsonPrimitive(decibels) else JsonNull
}
