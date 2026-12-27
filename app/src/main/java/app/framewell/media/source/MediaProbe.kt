package app.framewell.media.source

import android.content.Context
import android.net.Uri
import app.framewell.media.ImportException
import app.framewell.media.MediaFile
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.model.Rate
import app.framewell.model.SourceColorEvidence

internal data class ProbedMedia(
    val kind: MediaKind,
    val durationUs: Long,
    val width: Int,
    val height: Int,
    val hasAudio: Boolean,
    val frameRate: Rate? = null,
    val videoFacts: VideoTrackFacts? = null,
    val colourEvidence: SourceColorEvidence? = null,
)

private const val UNSUPPORTED = "Framewell can't import this file. Use a video, audio, or image file."

internal fun probeMedia(context: Context, uri: Uri): ProbedMedia =
    probeAudioVisual(context, uri) ?: probeImage(context, uri) ?: throw ImportException(UNSUPPORTED)

internal fun reprobeColourEvidence(
    context: Context,
    media: Media,
    selectedTrackIndex: Int? = null,
): SourceColorEvidence? = runCatching {
    val trackIndex = selectedTrackIndex ?: media.colourEvidence?.trackIndex
    if (trackIndex == null) return@runCatching probeMedia(context, Uri.parse(media.uri)).colourEvidence
    MediaFile.open(context, Uri.parse(media.uri)).use { file ->
        val tracks = sourceVideoTracks(file)
        val track = tracks.firstOrNull { it.index == trackIndex }
            ?: (if (selectedTrackIndex == null) tracks.firstOrNull() else null)
            ?: return@use null
        probeSourceColour(file, track.mime, track.index)
    }
}.getOrNull()
