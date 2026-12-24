package app.framewell.media.source

import android.media.MediaExtractor
import app.framewell.model.Rate
import kotlin.math.abs

private const val MICROS_PER_SECOND = 1_000_000.0
private const val RATE_TOLERANCE = 0.0003

internal fun videoFrameRate(extractor: MediaExtractor, trackIndex: Int): Rate? {
    extractor.selectTrack(trackIndex)
    var samples = 0L
    var first = Long.MAX_VALUE
    var last = Long.MIN_VALUE
    while (true) {
        val time = extractor.sampleTime
        if (time < 0L) break
        samples++
        first = minOf(first, time)
        last = maxOf(last, time)
        if (!extractor.advance()) break
    }
    return snapToCommonRate(samples - 1, last - first)
}

internal fun snapToCommonRate(intervals: Long, spanUs: Long): Rate? {
    if (intervals <= 0L || spanUs <= 0L) return null
    val measured = intervals * MICROS_PER_SECOND / spanUs
    val nearest = Rate.CommonRates.minByOrNull { abs(measured - it.perSecond()) } ?: return null
    val relativeError = abs(measured - nearest.perSecond()) / nearest.perSecond()
    return nearest.takeIf { relativeError <= RATE_TOLERANCE }
}
