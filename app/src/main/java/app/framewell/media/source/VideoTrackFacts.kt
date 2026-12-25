package app.framewell.media.source

import android.media.MediaFormat
import app.framewell.engine.askCore
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal data class VideoTrackFacts(
    val mime: String,
    val profile: Int?,
    val colourStandard: Int?,
    val colourTransfer: Int?,
    val colourRange: Int?,
) {
    fun describe(): String = askCore("media", "describeVideoTrack") {
        put("mime", mime)
        put("profile", profile)
        put("colourStandard", colourStandard)
        put("colourTransfer", colourTransfer)
        put("colourRange", colourRange)
    }.jsonPrimitive.content
}

internal fun videoTrackFacts(format: MediaFormat): VideoTrackFacts = VideoTrackFacts(
    mime = format.getString(MediaFormat.KEY_MIME).orEmpty(),
    profile = format.optionalInt(MediaFormat.KEY_PROFILE),
    colourStandard = format.optionalInt(MediaFormat.KEY_COLOR_STANDARD),
    colourTransfer = format.optionalInt(MediaFormat.KEY_COLOR_TRANSFER),
    colourRange = format.optionalInt(MediaFormat.KEY_COLOR_RANGE),
)

private fun MediaFormat.optionalInt(key: String): Int? = if (containsKey(key)) getInteger(key) else null
