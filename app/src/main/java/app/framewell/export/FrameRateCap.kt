package app.framewell.export

import android.content.Context
import android.media.MediaExtractor
import android.media.MediaFormat
import android.net.Uri
import android.util.Log
import app.framewell.model.ClipKind
import app.framewell.model.MediaKind
import app.framewell.model.Project
import java.io.IOException

private const val FPS_TOLERANCE = 1f
private const val VIDEO_MIME_PREFIX = "video/"

internal fun needsFrameRateCap(context: Context, project: Project, targetFps: Int): Boolean {
    val limit = targetFps + FPS_TOLERANCE
    if (project.frameRate > limit) return true
    return project.tracks.flatMap { it.clips }.filter { it.kind == ClipKind.media }.any { clip ->
        val media = project.mediaById(clip.mediaId)?.takeIf { it.kind == MediaKind.video } ?: return@any false
        val sourceFps = sourceFrameRate(context, Uri.parse(media.uri)) ?: return@any true
        sourceFps * clip.speed > limit
    }
}

private fun sourceFrameRate(context: Context, uri: Uri): Float? {
    val extractor = MediaExtractor()
    return try {
        extractor.setDataSource(context, uri, null)
        (0 until extractor.trackCount)
            .map { extractor.getTrackFormat(it) }
            .firstOrNull { it.getString(MediaFormat.KEY_MIME)?.startsWith(VIDEO_MIME_PREFIX) == true }
            ?.getNumber(MediaFormat.KEY_FRAME_RATE)
            ?.toFloat()
    } catch (failure: IOException) {
        Log.w("FrameRateCap", "Could not read the source frame rate", failure)
        null
    } finally {
        extractor.release()
    }
}
