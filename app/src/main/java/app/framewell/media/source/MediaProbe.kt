package app.framewell.media.source

import android.content.Context
import android.net.Uri
import app.framewell.media.ImportException
import app.framewell.media.MediaFile
import app.framewell.model.MediaKind
import app.framewell.model.Rate
import app.framewell.model.SourceColorEvidence
import app.framewell.model.StillEvidence
import app.framewell.model.VideoTrack

internal data class ProbedMedia(
    val kind: MediaKind,
    val durationUs: Long,
    val width: Int,
    val height: Int,
    val hasAudio: Boolean,
    val frameRate: Rate? = null,
    val videoFacts: VideoTrackFacts? = null,
    val colourEvidence: SourceColorEvidence? = null,
    val videoTracks: List<VideoTrack> = emptyList(),
    val selectedVideoTrackIndex: Int? = null,
    val stillEvidence: StillEvidence? = null,
)

private const val UNSUPPORTED = "Framewell can't import this file. Use a video, audio, or image file."

internal fun probeMedia(context: Context, uri: Uri): ProbedMedia =
    probeAudioVisual(context, uri) ?: probeImage(context, uri) ?: throw ImportException(UNSUPPORTED)

internal fun reprobeVideoTrack(context: Context, uri: Uri, trackIndex: Int): ProbedMedia? =
    probeAudioVisual(context, uri, trackIndex)

internal fun reprobeColourEvidence(
    context: Context,
    uri: Uri,
    trackIndex: Int,
): SourceColorEvidence? = runCatching {
    MediaFile.open(context, uri).use { file ->
        val track = sourceVideoTracks(file).firstOrNull { it.index == trackIndex } ?: return@use null
        probeSourceColour(file, track)
    }
}.getOrNull()
