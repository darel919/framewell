package app.framewell.export

import app.framewell.model.Rate
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class OutputIntegrityTest {
    private val fps = 10
    private val frameUs = 1_000_000L / fps
    private val sampleRate = 48_000
    private val accessUnitUs = AAC_ACCESS_UNIT_SAMPLES * 1_000_000L / sampleRate

    @Test
    fun conformingTimelineInAnyOrderHasNoIssue() {
        val video = LongArray(10) { it * frameUs }.reversedArray()
        val audio = longArrayOf(0L, 1_000_000L - accessUnitUs)
        assertNull(issueOf(expectation(frames = 10, hasAudio = true), timeline(video, audio)))
    }

    @Test
    fun halfFrameOfJitterIsTolerated() {
        val video = longArrayOf(0L, 100_000L, 250_000L)
        assertNull(issueOf(expectation(frames = 3, durationUs = 300_000L), timeline(video)))
    }

    @Test
    fun frameCountMismatchIsReported() {
        val issue = issueOf(expectation(frames = 11), timeline(LongArray(10) { it * frameUs }))
        assertEquals(IntegrityIssue.FrameCount(found = 10L, expected = 11L), issue)
    }

    @Test
    fun repeatedFrameIsReported() {
        val issue = issueOf(expectation(frames = 3), timeline(longArrayOf(0L, 100_000L, 100_000L)))
        assertEquals(IntegrityIssue.RepeatedFrame(atUs = 100_000L), issue)
    }

    @Test
    fun frameMoreThanHalfAFrameOffGridIsReported() {
        val issue = issueOf(expectation(frames = 3), timeline(longArrayOf(0L, 100_000L, 260_000L)))
        assertEquals(IntegrityIssue.OffGridFrame(atUs = 260_000L, offsetUs = 60_000L, frameUs = frameUs), issue)
    }

    @Test
    fun durationDriftBeyondOneFrameIsReported() {
        val video = LongArray(5) { it * frameUs }
        val issue = issueOf(expectation(frames = 5, durationUs = 1_000_000L), timeline(video))
        assertEquals(IntegrityIssue.Duration(actualUs = 500_000L, plannedUs = 1_000_000L), issue)
    }

    @Test
    fun expectedAudioWithoutSamplesIsReported() {
        val issue = issueOf(expectation(frames = 10, hasAudio = true), timeline(LongArray(10) { it * frameUs }))
        assertEquals(IntegrityIssue.AudioMissing, issue)
    }

    @Test
    fun audioAndVideoLengthsMustAgree() {
        val video = LongArray(10) { it * frameUs }
        val issue = issueOf(expectation(frames = 10, hasAudio = true), timeline(video, longArrayOf(0L, 500_000L)))
        assertEquals(IntegrityIssue.AvMismatch(videoUs = 1_000_000L, audioUs = 500_000L + accessUnitUs, toleranceUs = frameUs), issue)
    }

    private fun expectation(frames: Long, durationUs: Long = frames * frameUs, hasAudio: Boolean = false) =
        OutputExpectation(rate = Rate.whole(fps), durationUs = durationUs, frames = frames, hasAudio = hasAudio)

    private fun timeline(video: LongArray, audio: LongArray = LongArray(0)) =
        OutputTimeline(videoUs = video, audioUs = audio, audioSampleRate = sampleRate)

    private fun issueOf(expectation: OutputExpectation, timeline: OutputTimeline) =
        OutputIntegrity.firstIssue(expectation, timeline)
}
