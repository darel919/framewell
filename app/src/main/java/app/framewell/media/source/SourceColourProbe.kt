package app.framewell.media.source

import android.media.MediaExtractor
import android.media.MediaFormat
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.MediaFile
import app.framewell.model.SourceColorEvidence
import app.framewell.model.VideoTrack
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal fun sourceVideoTracks(file: MediaFile): List<VideoTrack> {
    val extractor = MediaExtractor()
    try {
        extractor.setSource(file)
        return (0 until extractor.trackCount).mapNotNull { index ->
            val mime = runCatching { extractor.getTrackFormat(index).getString(MediaFormat.KEY_MIME) }
                .getOrNull()
                ?.takeIf { it.startsWith("video/") }
                ?: return@mapNotNull null
            val format = extractor.getTrackFormat(index)
            VideoTrack(
                index = index,
                mime = mime,
                width = format.integer(MediaFormat.KEY_WIDTH) ?: 0,
                height = format.integer(MediaFormat.KEY_HEIGHT) ?: 0,
                rotation = format.integer("rotation-degrees") ?: 0,
            )
        }
    } finally {
        extractor.release()
    }
}

internal fun probeSourceColour(file: MediaFile, track: VideoTrack): SourceColorEvidence? =
    runCatching {
        val extractor = MediaExtractor()
        try {
            extractor.setSource(file)
            val index = track.index
            if (index !in 0 until extractor.trackCount) return null
            val format = extractor.getTrackFormat(index)
            if (format.getString(MediaFormat.KEY_MIME) != track.mime) return null
            extractor.selectTrack(index)
            val decoder = probeDecoderColour(extractor, format, track.mime)
            val result = askCore("interpretation", "probeAndroid") {
                put("trackIndex", index)
                put("streamId", format.integer("track-id"))
                put("mime", track.mime)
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
