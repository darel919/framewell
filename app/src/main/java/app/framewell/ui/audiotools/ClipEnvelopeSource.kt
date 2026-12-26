package app.framewell.ui.audiotools

import android.content.Context
import android.net.Uri
import app.framewell.audio.analysis.AudioEnvelope
import app.framewell.audio.analysis.sampleTimelineEnvelope
import app.framewell.audio.analysis.sourcePeakRange
import app.framewell.media.MediaJob
import app.framewell.model.Clip
import app.framewell.model.Media
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext

private const val SAMPLE_RATE_HZ = 48_000
private const val FRAMES_PER_PEAK = 960
private const val PEAK_HOP_US = FRAMES_PER_PEAK * 1_000_000L / SAMPLE_RATE_HZ
private const val ENVELOPE_HOP_US = PEAK_HOP_US

internal suspend fun loadClipEnvelope(context: Context, media: Media, clip: Clip): AudioEnvelope = withContext(Dispatchers.IO) {
    val window = sourcePeakRange(clip, PEAK_HOP_US)
    val coroutine = currentCoroutineContext()
    val peaks = decodePeakWindow(context, media, window) { coroutine.ensureActive() }
    sampleTimelineEnvelope(peaks, window.first * PEAK_HOP_US, PEAK_HOP_US, clip, ENVELOPE_HOP_US)
}

private fun decodePeakWindow(context: Context, media: Media, window: LongRange, checkpoint: () -> Unit): FloatArray {
    return MediaJob.peaks(context, Uri.parse(media.uri), SAMPLE_RATE_HZ, FRAMES_PER_PEAK, window.first, window.last).use { job ->
        job.consume(checkpoint = checkpoint)
        job.finish()
    }
}
