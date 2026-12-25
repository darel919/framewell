package app.framewell.playback

import androidx.media3.common.PlaybackParameters
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.put

internal class PlaybackTimeline(
    private val startsUs: LongArray,
    private val rates: List<PlaybackParameters>,
) {
    private val timeline: JsonObject = buildJsonObject {
        put("startsUs", JsonArray(startsUs.map { start -> JsonPrimitive(start) }))
        put("speeds", JsonArray(rates.map { rate -> JsonPrimitive(rate.speed) }))
    }

    fun indexAt(timeUs: Long): Int = askCore("playback", "timelineIndex") {
        put("timeline", timeline)
        put("timeUs", timeUs)
    }.jsonPrimitive.int

    fun offsetMs(index: Int, timeUs: Long): Long = askCore("playback", "timelineOffsetMs") {
        put("timeline", timeline)
        put("index", index)
        put("timeUs", timeUs)
    }.jsonPrimitive.long

    fun projectUs(index: Int, positionMs: Long): Long = askCore("playback", "timelineProjectUs") {
        put("timeline", timeline)
        put("index", index)
        put("positionMs", positionMs)
    }.jsonPrimitive.long

    fun rateAt(index: Int): PlaybackParameters = rates[index]
}

@Serializable
private data class RateReply(val speed: Float, val pitch: Float)

internal fun playbackRate(clip: Clip): PlaybackParameters {
    val reply = askCore("playback", "playbackRate") {
        put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), clip))
    }
    val rate = CoreJson.format.decodeFromJsonElement(RateReply.serializer(), reply)
    return PlaybackParameters(rate.speed, rate.pitch)
}
