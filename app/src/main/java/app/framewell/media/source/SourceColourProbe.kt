package app.framewell.media.source

import android.media.MediaExtractor
import android.media.MediaFormat
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.MediaFile
import app.framewell.model.SourceColorEvidence
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.put

internal data class SourceVideoTrack(val index: Int, val mime: String)

internal fun sourceVideoTracks(file: MediaFile): List<SourceVideoTrack> {
    val extractor = MediaExtractor()
    try {
        extractor.setSource(file)
        return (0 until extractor.trackCount).mapNotNull { index ->
            val mime = runCatching { extractor.getTrackFormat(index).getString(MediaFormat.KEY_MIME) }
                .getOrNull()
                ?.takeIf { it.startsWith("video/") }
                ?: return@mapNotNull null
            SourceVideoTrack(index, mime)
        }
    } finally {
        extractor.release()
    }
}

internal fun probeSourceColour(
    file: MediaFile,
    mime: String,
    selectedTrackIndex: Int? = null,
): SourceColorEvidence? =
    runCatching {
        val extractor = MediaExtractor()
        try {
            extractor.setSource(file)
            val index = selectedTrackIndex ?: selectVideoTrack(extractor, mime) ?: return null
            if (index !in 0 until extractor.trackCount) return null
            val format = extractor.getTrackFormat(index)
            if (format.getString(MediaFormat.KEY_MIME) != mime) return null
            extractor.selectTrack(index)
            val decoder = probeDecoderColour(extractor, format, mime)
            val result = askCore("interpretation", "probeAndroid") {
                put("trackIndex", index)
                put("streamId", format.integer("track-id"))
                put("mime", mime)
                put("fd", file.fd)
                put("offset", file.offset)
                put("length", file.length)
                put("format", format.colourFacts())
                decoder?.let { put("decoder", it) }
            }
            CoreJson.format.decodeFromJsonElement(SourceColorEvidence.serializer(), result)
        } finally {
            extractor.release()
        }
    }.getOrNull()

private fun selectVideoTrack(extractor: MediaExtractor, mime: String): Int? {
    val tracks = (0 until extractor.trackCount).map {
        extractor.getTrackFormat(it).getString(MediaFormat.KEY_MIME)
    }
    val selected = askCore("interpretation", "selectVideoTrack") {
        put("tracks", JsonArray(tracks.map(::JsonPrimitive)))
        put("mime", mime)
    }
    return (selected as JsonPrimitive).intOrNull
}

private fun MediaExtractor.setSource(file: MediaFile) {
    val descriptor = android.os.ParcelFileDescriptor.fromFd(file.fd)
    descriptor.use {
        if (file.length >= 0) setDataSource(it.fileDescriptor, file.offset, file.length)
        else setDataSource(it.fileDescriptor)
    }
}

internal fun MediaFormat.integer(key: String): Int? = runCatching { getInteger(key) }.getOrNull()

internal fun MediaFormat.colourFacts(): JsonObject = buildJsonObject {
    put("standard", integer(MediaFormat.KEY_COLOR_STANDARD))
    put("transfer", integer(MediaFormat.KEY_COLOR_TRANSFER))
    put("range", integer(MediaFormat.KEY_COLOR_RANGE))
    put("profile", integer(MediaFormat.KEY_PROFILE))
    if (containsKey(MediaFormat.KEY_HDR_STATIC_INFO)) {
        put("staticMetadata", getByteBuffer(MediaFormat.KEY_HDR_STATIC_INFO)?.hasRemaining() == true)
    }
    if (containsKey(MediaFormat.KEY_HDR10_PLUS_INFO)) {
        put("dynamicMetadata", getByteBuffer(MediaFormat.KEY_HDR10_PLUS_INFO)?.hasRemaining() == true)
    }
}
