package app.framewell.media.source

import android.content.Context
import android.media.MediaExtractor
import android.media.MediaFormat
import android.media.MediaMetadataRetriever
import android.net.Uri
import app.framewell.model.MediaKind
import app.framewell.model.Rate

private data class Tracks(
    val hasVideo: Boolean,
    val hasAudio: Boolean,
    val frameRate: Rate?,
    val video: VideoTrackFacts?,
)

internal fun probeAudioVisual(context: Context, uri: Uri): ProbedMedia? {
    val tracks = readTracks(context, uri)?.takeIf { it.hasVideo || it.hasAudio } ?: return null
    return MediaMetadataRetriever().use { retriever ->
        retriever.setDataSource(context, uri)
        retriever.toProbedMedia(tracks)
    }
}

private fun readTracks(context: Context, uri: Uri): Tracks? {
    val extractor = MediaExtractor()
    return try {
        extractor.setDataSource(context, uri, null)
        val formats = (0 until extractor.trackCount).map { extractor.getTrackFormat(it) }
        val mimes = formats.map { it.getString(MediaFormat.KEY_MIME).orEmpty() }
        val videoTrack = mimes.indexOfFirst { it.startsWith("video/") }
        Tracks(
            hasVideo = videoTrack >= 0,
            hasAudio = mimes.any { it.startsWith("audio/") },
            frameRate = if (videoTrack >= 0) videoFrameRate(extractor, videoTrack) else null,
            video = formats.getOrNull(videoTrack)?.let(::videoTrackFacts),
        )
    } catch (error: Exception) {
        null
    } finally {
        extractor.release()
    }
}

private fun MediaMetadataRetriever.toProbedMedia(tracks: Tracks): ProbedMedia {
    val rotation = extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_ROTATION)?.toIntOrNull() ?: 0
    val rawWidth = extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH)?.toIntOrNull() ?: 0
    val rawHeight = extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT)?.toIntOrNull() ?: 0
    val quarterTurn = rotation == 90 || rotation == 270
    return ProbedMedia(
        kind = if (tracks.hasVideo) MediaKind.video else MediaKind.audio,
        durationUs = (extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)?.toLongOrNull() ?: 0L) * 1_000L,
        width = if (quarterTurn) rawHeight else rawWidth,
        height = if (quarterTurn) rawWidth else rawHeight,
        hasAudio = tracks.hasAudio,
        frameRate = tracks.frameRate,
        videoFacts = tracks.video,
    )
}
