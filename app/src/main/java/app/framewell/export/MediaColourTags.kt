package app.framewell.export

import android.media.MediaFormat
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

private const val FROM_PLATFORM = "androidMediaFormat"
private const val NOT_EXPOSED = "notExposed"

internal fun MediaFormat.outputTags(): JsonObject = buildJsonObject {
    put("mime", getString(MediaFormat.KEY_MIME))
    put("standard", optionalInt(MediaFormat.KEY_COLOR_STANDARD))
    put("transfer", optionalInt(MediaFormat.KEY_COLOR_TRANSFER))
    put("range", optionalInt(MediaFormat.KEY_COLOR_RANGE))
    put("colourSources", colourSources())
    put("profile", optionalInt(MediaFormat.KEY_PROFILE))
    put("width", optionalInt(MediaFormat.KEY_WIDTH))
    put("height", optionalInt(MediaFormat.KEY_HEIGHT))
    put("pixelFormat", optionalInt(MediaFormat.KEY_COLOR_FORMAT))
    put("hdrStatic", getByteBuffer(MediaFormat.KEY_HDR_STATIC_INFO)?.hasRemaining() == true)
}

private fun MediaFormat.colourSources(): JsonObject = buildJsonObject {
    put("standard", platformSource(MediaFormat.KEY_COLOR_STANDARD))
    put("transfer", platformSource(MediaFormat.KEY_COLOR_TRANSFER))
    put("range", platformSource(MediaFormat.KEY_COLOR_RANGE))
    put("matrix", NOT_EXPOSED)
}

private fun MediaFormat.platformSource(key: String): String =
    if (containsKey(key)) FROM_PLATFORM else NOT_EXPOSED

internal fun MediaFormat.optionalInt(key: String): Int? = if (containsKey(key)) getInteger(key) else null
