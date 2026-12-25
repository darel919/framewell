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
    private val primingUs = AAC_PRIMING_SAMPLES * 1_000_000L / sampleRate

    @Test
    fun conformingTimelineInAnyOrderHasNoIssue() {
        val video = tenFrames().reversedArray()
        assertNull(issueOf(expectation(frames = 10, hasAudio = true), timeline(video, aacStream(0L, 47))))
    }

    @Test
    fun halfFrameOfJitterIsTolerated() {
        val video = longArrayOf(0L, 100_000L, 250_000L)
        assertNull(issueOf(expectation(frames = 3, durationUs = 300_000L), timeline(video)))
    }

    @Test
    fun positivelyWrongColourTagFailsTheGate() {
        val hlg = ColourTags(ColourStandard.BT2020, ColourTransfer.HLG)
        val issue = issueOf(expectation(frames = 10), timeline(tenFrames(), colour = hlg))
        assertEquals(IntegrityIssue.Colour(ColourIssue(expectedHdr = false, found = hlg)), issue)
    }

    @Test
    fun absentColourTagDoesNotFailHdrExport() {
        assertNull(issueOf(expectation(frames = 10, hdr = true), timeline(tenFrames())))
    }

    @Test
    fun frameCountMismatchIsReported() {
        val issue = issueOf(expectation(frames = 11), timeline(tenFrames()))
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
        assertEquals(IntegrityIssue.OffGridFrame(atUs = 260_000L, offsetUs = 60_000L, frameUs = frameUs / 2), issue)
    }

    @Test
    fun durationDriftBeyondOneFrameIsReported() {
        val video = LongArray(5) { it * frameUs }
        val issue = issueOf(expectation(frames = 5, durationUs = 1_000_000L), timeline(video))
        assertEquals(IntegrityIssue.Duration(actualUs = 500_000L, plannedUs = 1_000_000L), issue)
    }

    @Test
    fun expectedAudioWithoutSamplesIsReported() {
        val issue = issueOf(expectation(frames = 10, hasAudio = true), timeline(tenFrames()))
        assertEquals(IntegrityIssue.AudioMissing, issue)
    }

    @Test
    fun rasterMismatchIsReported() {
        val issue = issueOf(
            expectation(frames = 10, raster = OutputSize(1080, 1920)),
            timeline(tenFrames(), raster = OutputSize(720, 1280)),
        )
        assertEquals(IntegrityIssue.Raster(found = OutputSize(720, 1280), expected = OutputSize(1080, 1920)), issue)
    }

    @Test
    fun audioOffsetByOneSecondFailsWithEqualSpan() {
        val issue = issueOf(expectation(frames = 10, hasAudio = true), timeline(tenFrames(), aacStream(1_000_000L, 47)))
        assertEquals(IntegrityIssue.AudioStart(offsetUs = 1_000_000L, limitUs = frameUs), issue)
    }

    @Test
    fun audioStartingFarLateOrEarlyFails() {
        val late = issueOf(expectation(frames = 10, hasAudio = true), timeline(tenFrames(), aacStream(200_000L, 47)))
        val early = issueOf(expectation(frames = 10, hasAudio = true), timeline(tenFrames(), aacStream(-200_000L, 47)))
        assertEquals(IntegrityIssue.AudioStart(offsetUs = 200_000L, limitUs = frameUs), late)
        assertEquals(IntegrityIssue.AudioStart(offsetUs = -200_000L, limitUs = frameUs + primingUs), early)
    }

    @Test
    fun audioEndingEarlyIsReported() {
        val issue = issueOf(expectation(frames = 10, hasAudio = true), timeline(tenFrames(), aacStream(0L, 23)))
        assertEquals(IntegrityIssue.AudioEnd(offsetUs = 23 * accessUnitUs - 1_000_000L, limitUs = frameUs), issue)
    }

    @Test
    fun audioGapIsReported() {
        val audio = (0 until 47).filter { it != 20 }.map { it * accessUnitUs }.toLongArray()
        val issue = issueOf(expectation(frames = 10, hasAudio = true), timeline(tenFrames(), audio))
        assertEquals(IntegrityIssue.AudioGap(atUs = 20 * accessUnitUs, gapUs = accessUnitUs), issue)
    }

    @Test
    fun duplicateAudioTimestampIsReported() {
        val audio = aacStream(0L, 47).also { it[2] = it[1] }
        val issue = issueOf(expectation(frames = 10, hasAudio = true), timeline(tenFrames(), audio))
        assertEquals(IntegrityIssue.AudioOrder(atUs = accessUnitUs), issue)
    }

    @Test
    fun aacPrimingBeforeStartAndPaddingAfterEndPass() {
        val audio = aacStream(-primingUs, 50)
        assertNull(issueOf(expectation(frames = 10, hasAudio = true), timeline(tenFrames(), audio)))
    }

    private fun tenFrames(): LongArray = LongArray(10) { it * frameUs }

    private fun aacStream(startUs: Long, count: Int): LongArray = LongArray(count) { startUs + it * accessUnitUs }

    private fun expectation(
        frames: Long,
        durationUs: Long = frames * frameUs,
        hasAudio: Boolean = false,
        raster: OutputSize? = null,
        hdr: Boolean = false,
    ) = OutputExpectation(
        rate = Rate.whole(fps),
        durationUs = durationUs,
        frames = frames,
        hasAudio = hasAudio,
        raster = raster,
        hdr = hdr,
    )

    private fun timeline(
        video: LongArray,
        audio: LongArray = LongArray(0),
        raster: OutputSize = OutputSize(1080, 1920),
        colour: ColourTags = ColourTags.UNTAGGED,
    ) = OutputTimeline(
        videoUs = video,
        audioUs = audio,
        audioSampleRate = sampleRate,
        audioChannels = EXPORT_AUDIO_CHANNELS,
        raster = raster,
        colour = colour,
    )

    private fun issueOf(expectation: OutputExpectation, timeline: OutputTimeline) =
        OutputIntegrity.firstIssue(expectation, timeline)
}
