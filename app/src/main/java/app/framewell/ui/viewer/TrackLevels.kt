package app.framewell.ui.viewer

import androidx.compose.runtime.Composable
import androidx.compose.runtime.produceState
import androidx.compose.ui.platform.LocalContext
import app.framewell.media.WaveformCache
import app.framewell.model.Media
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.render.timeline.TrackSelection
import kotlin.math.log10

private const val WAVEFORM_PEAKS_PER_SECOND = 50L
private const val MICROS_PER_SECOND = 1_000_000L

@Composable
fun rememberPeaks(media: Media?): FloatArray? {
    val context = LocalContext.current
    return produceState<FloatArray?>(initialValue = null, key1 = media?.id) {
        value = null
        if (media == null || !media.hasAudio) return@produceState
        value = runCatching { WaveformCache(context).peaks(media) }
            .onFailure { context.logFailure("Waveform failed", it) }
            .getOrNull()
    }.value
}

fun peakIndexAt(count: Int, sourceUs: Long): Int =
    (sourceUs * WAVEFORM_PEAKS_PER_SECOND / MICROS_PER_SECOND).toInt().coerceIn(0, count - 1)

fun peakDbAt(peaks: FloatArray, sourceUs: Long): Float {
    if (peaks.isEmpty()) return SILENCE_DB
    val peak = peaks[peakIndexAt(peaks.size, sourceUs)]
    return if (peak <= 0f) SILENCE_DB else (20f * log10(peak)).coerceAtLeast(SILENCE_DB)
}

@Composable
fun rememberTrackLevelDb(project: Project, track: Track, playheadUs: Long): Float {
    val clip = track.clips.firstOrNull { it.covers(playheadUs) }
    val media = clip?.mediaId?.let(project::mediaById)
    val peaks = rememberPeaks(media)
    if (clip == null || peaks == null || TrackSelection.isInactive(project, track)) return SILENCE_DB
    if (!TrackSelection.playsSound(clip, media)) return SILENCE_DB
    val levelDb = peakDbAt(peaks, clip.sourceTimeAt(playheadUs))
    if (levelDb <= SILENCE_DB) return SILENCE_DB
    return (levelDb + clip.gainDb + track.gainDb).coerceAtLeast(SILENCE_DB)
}
