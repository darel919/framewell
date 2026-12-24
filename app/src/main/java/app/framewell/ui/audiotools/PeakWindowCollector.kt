package app.framewell.ui.audiotools

import app.framewell.media.decode.PeakAccumulator

internal const val SAMPLE_RATE_HZ = 48_000
internal const val FRAMES_PER_PEAK = 960
internal const val PEAK_HOP_US = FRAMES_PER_PEAK * 1_000_000L / SAMPLE_RATE_HZ

private const val CHANNELS = 2

internal class WindowComplete : RuntimeException()

internal class PeakWindowCollector(window: LongRange) {
    private val accumulator = PeakAccumulator(FRAMES_PER_PEAK)
    private val firstFrame = window.first * FRAMES_PER_PEAK
    private val endFrame = (window.last + 1) * FRAMES_PER_PEAK
    private var position = 0L

    fun startAt(originUs: Long) {
        position = originUs * SAMPLE_RATE_HZ / 1_000_000L
    }

    fun accept(stereo: FloatArray) {
        val frames = (stereo.size / CHANNELS).toLong()
        val from = (firstFrame - position).coerceIn(0L, frames)
        val to = (endFrame - position).coerceIn(0L, frames)
        if (to > from) accumulator.push(stereo.copyOfRange(from.toInt() * CHANNELS, to.toInt() * CHANNELS))
        position += frames
        if (position >= endFrame) throw WindowComplete()
    }

    fun peaks(): FloatArray = accumulator.finish()
}
