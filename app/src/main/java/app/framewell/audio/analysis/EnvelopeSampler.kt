package app.framewell.audio.analysis

import app.framewell.model.Clip

fun sourcePeakRange(clip: Clip, peakHopUs: Long): LongRange {
    val sourceEndUs = clip.sourceInUs + (clip.durationUs * clip.speed.toDouble()).toLong()
    val first = clip.sourceInUs / peakHopUs
    val last = (sourceEndUs + peakHopUs - 1) / peakHopUs - 1
    return first..last
}

fun sampleTimelineEnvelope(
    peaks: FloatArray,
    peaksOriginUs: Long,
    peakHopUs: Long,
    clip: Clip,
    hopUs: Long,
): AudioEnvelope {
    val frames = ((clip.durationUs + hopUs - 1) / hopUs).toInt()
    val values = FloatArray(frames) { frame ->
        val fromUs = sourceUsAt(clip, frame * hopUs)
        val toUs = sourceUsAt(clip, (frame + 1) * hopUs)
        maxPeak(peaks, peaksOriginUs, peakHopUs, fromUs, toUs)
    }
    return AudioEnvelope(clip.startUs, clip.durationUs, hopUs, values)
}

private fun sourceUsAt(clip: Clip, localUs: Long): Long =
    clip.sourceInUs + (minOf(localUs, clip.durationUs) * clip.speed.toDouble()).toLong()

private fun maxPeak(peaks: FloatArray, originUs: Long, hopUs: Long, fromUs: Long, toUs: Long): Float {
    val first = ((fromUs - originUs) / hopUs).toInt().coerceAtLeast(0)
    val end = minOf(maxOf(first + 1, ((toUs - originUs + hopUs - 1) / hopUs).toInt()), peaks.size)
    var maximum = 0f
    for (index in first until end) maximum = maxOf(maximum, peaks[index])
    return maximum
}
