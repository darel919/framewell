package app.framewell.ui.audiotools

import android.content.Context
import android.net.Uri
import app.framewell.audio.analysis.AudioEnvelope
import app.framewell.audio.analysis.sampleTimelineEnvelope
import app.framewell.audio.analysis.sourcePeakRange
import app.framewell.media.PcmDecoder
import app.framewell.model.Clip
import app.framewell.model.Media
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext

private const val ENVELOPE_HOP_US = PEAK_HOP_US

internal suspend fun loadClipEnvelope(context: Context, media: Media, clip: Clip): AudioEnvelope = withContext(Dispatchers.IO) {
    val window = sourcePeakRange(clip, PEAK_HOP_US)
    val coroutine = currentCoroutineContext()
    val peaks = decodeWindow(context, media, window) { coroutine.ensureActive() }
    sampleTimelineEnvelope(peaks, window.first * PEAK_HOP_US, PEAK_HOP_US, clip, ENVELOPE_HOP_US)
}

private fun decodeWindow(context: Context, media: Media, window: LongRange, checkpoint: () -> Unit): FloatArray {
    val collector = PeakWindowCollector(window)
    try {
        PcmDecoder.decode(
            context,
            Uri.parse(media.uri),
            SAMPLE_RATE_HZ,
            startUs = window.first * PEAK_HOP_US,
            onOrigin = collector::startAt,
        ) { stereo ->
            checkpoint()
            collector.accept(stereo)
        }
    } catch (complete: WindowComplete) {
        return collector.peaks()
    }
    return collector.peaks()
}
