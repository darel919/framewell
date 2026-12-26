package app.framewell.export

import android.media.MediaFormat
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal fun MediaFormat.outputTags(): JsonObject = buildJsonObject {
    put("mime", getString(MediaFormat.KEY_MIME))
    put("standard", optionalInt(MediaFormat.KEY_COLOR_STANDARD))
    put("transfer", optionalInt(MediaFormat.KEY_COLOR_TRANSFER))
    put("range", optionalInt(MediaFormat.KEY_COLOR_RANGE))
    put("profile", optionalInt(MediaFormat.KEY_PROFILE))
    put("width", optionalInt(MediaFormat.KEY_WIDTH))
    put("height", optionalInt(MediaFormat.KEY_HEIGHT))
    put("pixelFormat", optionalInt(MediaFormat.KEY_COLOR_FORMAT))
    put("hdrStatic", getByteBuffer(MediaFormat.KEY_HDR_STATIC_INFO)?.hasRemaining() == true)
}

internal fun MediaFormat.optionalInt(key: String): Int? = if (containsKey(key)) getInteger(key) else null
