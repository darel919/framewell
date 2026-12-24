package app.framewell.media.source

import android.content.Context
import android.net.Uri
import app.framewell.media.ImportException
import app.framewell.model.MediaKind

internal data class ProbedMedia(
    val kind: MediaKind,
    val durationUs: Long,
    val width: Int,
    val height: Int,
    val hasAudio: Boolean,
)

private const val UNSUPPORTED = "Framewell can't import this file. Use a video, audio, or image file."

internal fun probeMedia(context: Context, uri: Uri): ProbedMedia =
    probeAudioVisual(context, uri) ?: probeImage(context, uri) ?: throw ImportException(UNSUPPORTED)
