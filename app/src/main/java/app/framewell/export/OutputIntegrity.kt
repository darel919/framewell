package app.framewell.export

import app.framewell.model.Rate
import kotlin.math.abs

internal const val MICROS_PER_SECOND = 1_000_000L
internal const val EXPORT_AUDIO_CHANNELS = 2

internal data class OutputExpectation(
    val rate: Rate,
    val durationUs: Long,
    val frames: Long,
    val hasAudio: Boolean,
    val raster: OutputSize?,
    val hdr: Boolean,
    val audioChannels: Int = EXPORT_AUDIO_CHANNELS,
)

internal class OutputTimeline(
    val videoUs: LongArray,
    val audioUs: LongArray,
    val audioSampleRate: Int,
    val audioChannels: Int,
    val raster: OutputSize,
    val colour: ColourTags,
)

internal sealed interface IntegrityIssue {
    data class FrameCount(val found: Long, val expected: Long) : IntegrityIssue

    data class RepeatedFrame(val atUs: Long) : IntegrityIssue

    data class OffGridFrame(val atUs: Long, val offsetUs: Long, val frameUs: Long) : IntegrityIssue

    data class Duration(val actualUs: Long, val plannedUs: Long) : IntegrityIssue

    data class Raster(val found: OutputSize, val expected: OutputSize) : IntegrityIssue

    data class Colour(val issue: ColourIssue) : IntegrityIssue

    data object AudioMissing : IntegrityIssue

    data class AudioChannels(val found: Int, val expected: Int) : IntegrityIssue

    data class AudioStart(val offsetUs: Long, val limitUs: Long) : IntegrityIssue

    data class AudioEnd(val offsetUs: Long, val limitUs: Long) : IntegrityIssue

    data class AudioGap(val atUs: Long, val gapUs: Long) : IntegrityIssue

    data class AudioOrder(val atUs: Long) : IntegrityIssue
}

internal object OutputIntegrity {
    fun firstIssue(expectation: OutputExpectation, timeline: OutputTimeline): IntegrityIssue? {
        val video = timeline.videoUs.sortedCopy()
        return countIssue(expectation, video)
            ?: rasterIssue(expectation, timeline.raster)
            ?: colourIssue(expectation, timeline.colour)
            ?: timingIssue(expectation.rate, video)
            ?: durationIssue(expectation, video)
            ?: AudioIntegrity.firstIssue(expectation, timeline, video)
    }

    private fun LongArray.sortedCopy(): LongArray = copyOf().also { it.sort() }

    private fun countIssue(expectation: OutputExpectation, video: LongArray): IntegrityIssue? {
        val found = video.size.toLong()
        return if (found == expectation.frames) null else IntegrityIssue.FrameCount(found, expectation.frames)
    }

    private fun rasterIssue(expectation: OutputExpectation, found: OutputSize): IntegrityIssue? {
        val expected = expectation.raster ?: return null
        return if (found == expected) null else IntegrityIssue.Raster(found, expected)
    }

    private fun colourIssue(expectation: OutputExpectation, found: ColourTags): IntegrityIssue? =
        ColourCheck.firstIssue(expectation.hdr, found)?.let(IntegrityIssue::Colour)

    private fun timingIssue(rate: Rate, video: LongArray): IntegrityIssue? {
        if (video.isEmpty()) return null
        val anchor = video[0]
        val frameUs = rate.timeUs(1L)
        for (index in video.indices) {
            if (index > 0 && video[index] == video[index - 1]) return IntegrityIssue.RepeatedFrame(video[index])
            val offset = video[index] - (anchor + rate.timeUs(index.toLong()))
            if (2L * rate.num * abs(offset) > MICROS_PER_SECOND * rate.den) return IntegrityIssue.OffGridFrame(video[index], offset, frameUs / 2)
        }
        return null
    }

    private fun durationIssue(expectation: OutputExpectation, video: LongArray): IntegrityIssue? {
        if (video.isEmpty()) return null
        val rate = expectation.rate
        val frameScaled = MICROS_PER_SECOND * rate.den
        val actualScaled = (video.last() - video.first()) * rate.num + frameScaled
        val plannedScaled = expectation.durationUs * rate.num
        if (abs(actualScaled - plannedScaled) <= frameScaled) return null
        return IntegrityIssue.Duration(actualScaled / rate.num, expectation.durationUs)
    }
}
