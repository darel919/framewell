package app.framewell.media.source

import android.media.MediaFormat
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.MediaColour
import kotlinx.serialization.builtins.nullable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal data class VideoTrackFacts(
    val mime: String,
    val profile: Int?,
    val colourStandard: Int?,
    val colourTransfer: Int?,
    val colourRange: Int?,
) {
    fun describe(): String = ask("describeVideoTrack").jsonPrimitive.content

    fun colour(): MediaColour? =
        CoreJson.format.decodeFromJsonElement(MediaColour.serializer().nullable, ask("videoTrackColour"))

    private fun ask(op: String): JsonElement = askCore("media", op) {
        put("mime", mime)
        put("profile", profile)
        put("colourStandard", colourStandard)
        put("colourTransfer", colourTransfer)
        put("colourRange", colourRange)
    }
}

internal fun videoTrackFacts(format: MediaFormat): VideoTrackFacts = VideoTrackFacts(
    mime = format.getString(MediaFormat.KEY_MIME).orEmpty(),
    profile = format.optionalInt(MediaFormat.KEY_PROFILE),
    colourStandard = format.optionalInt(MediaFormat.KEY_COLOR_STANDARD),
    colourTransfer = format.optionalInt(MediaFormat.KEY_COLOR_TRANSFER),
    colourRange = format.optionalInt(MediaFormat.KEY_COLOR_RANGE),
)

private fun MediaFormat.optionalInt(key: String): Int? = if (containsKey(key)) getInteger(key) else null
