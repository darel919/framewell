package app.framewell.export

import kotlin.math.abs
import kotlin.math.max

internal const val AAC_ACCESS_UNIT_SAMPLES = 1024L
private const val MICROS_PER_SECOND = 1_000_000L

internal data class OutputExpectation(
    val fps: Int,
    val durationUs: Long,
    val frames: Long,
    val hasAudio: Boolean,
)

internal class OutputTimeline(
    val videoUs: LongArray,
    val audioUs: LongArray,
    val audioSampleRate: Int,
)

internal sealed interface IntegrityIssue {
    data class FrameCount(val found: Long, val expected: Long) : IntegrityIssue

    data class RepeatedFrame(val atUs: Long) : IntegrityIssue

    data class OffGridFrame(val atUs: Long, val offsetUs: Long, val frameUs: Long) : IntegrityIssue

    data class Duration(val actualUs: Long, val plannedUs: Long) : IntegrityIssue

    data object AudioMissing : IntegrityIssue

    data class AvMismatch(val videoUs: Long, val audioUs: Long, val toleranceUs: Long) : IntegrityIssue
}

internal object OutputIntegrity {
    fun firstIssue(expectation: OutputExpectation, timeline: OutputTimeline): IntegrityIssue? {
        val video = timeline.videoUs.sortedCopy()
        return countIssue(expectation, video)
            ?: timingIssue(expectation.fps, video)
            ?: durationIssue(expectation, video)
            ?: audioIssue(expectation, timeline, video)
    }

    private fun LongArray.sortedCopy(): LongArray = copyOf().also { it.sort() }

    private fun countIssue(expectation: OutputExpectation, video: LongArray): IntegrityIssue? {
        val found = video.size.toLong()
        return if (found == expectation.frames) null else IntegrityIssue.FrameCount(found, expectation.frames)
    }

    private fun timingIssue(fps: Int, video: LongArray): IntegrityIssue? {
        if (video.isEmpty()) return null
        val anchor = video[0]
        val frameUs = MICROS_PER_SECOND / fps
        for (index in video.indices) {
            if (index > 0 && video[index] == video[index - 1]) return IntegrityIssue.RepeatedFrame(video[index])
            val offset = video[index] - (anchor + index * MICROS_PER_SECOND / fps)
            if (2L * fps * abs(offset) > MICROS_PER_SECOND) return IntegrityIssue.OffGridFrame(video[index], offset, frameUs)
        }
        return null
    }

    private fun durationIssue(expectation: OutputExpectation, video: LongArray): IntegrityIssue? {
        if (video.isEmpty()) return null
        val fps = expectation.fps.toLong()
        val actualScaled = (video.last() - video.first()) * fps + MICROS_PER_SECOND
        val plannedScaled = expectation.durationUs * fps
        if (abs(actualScaled - plannedScaled) <= MICROS_PER_SECOND) return null
        return IntegrityIssue.Duration(actualScaled / fps, expectation.durationUs)
    }

    private fun audioIssue(expectation: OutputExpectation, timeline: OutputTimeline, video: LongArray): IntegrityIssue? {
        if (!expectation.hasAudio) return null
        val audio = timeline.audioUs
        if (audio.isEmpty() || timeline.audioSampleRate <= 0) return IntegrityIssue.AudioMissing
        if (video.isEmpty()) return null
        val frameUs = MICROS_PER_SECOND / expectation.fps
        val accessUnitUs = AAC_ACCESS_UNIT_SAMPLES * MICROS_PER_SECOND / timeline.audioSampleRate
        val videoUs = video.last() - video.first() + frameUs
        val audioUs = audio.max() - audio.min() + accessUnitUs
        val toleranceUs = max(frameUs, 2 * accessUnitUs)
        return if (abs(videoUs - audioUs) <= toleranceUs) null else IntegrityIssue.AvMismatch(videoUs, audioUs, toleranceUs)
    }
}
