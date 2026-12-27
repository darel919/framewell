package app.framewell.ui.viewer

import android.content.Context
import android.net.Uri
import app.framewell.media.MediaJob
import app.framewell.model.Media
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

suspend fun decodeAudioWindow(
    context: Context,
    media: Media,
    startUs: Long,
    endUs: Long,
    sampleRate: Int,
    mono: Boolean,
): FloatArray = withContext(Dispatchers.IO) {
    MediaJob.window(context, Uri.parse(media.uri), sampleRate, startUs, endUs, mono).use { job ->
        job.consumePaced(context)
        job.finish()
    }
}
