package app.framewell.preview

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class FrameTimingTest {
    @Test
    fun steadyPreviewCadenceDropsNothingAndOnlyTheTimelineComparisonFlags() {
        val frames = (0 until 30).map { it * 1000L / 30 }
        val timing = measureFrameTiming(frames, previewFps = 30f)
        assertEquals(0, timing.droppedFrames)
        assertFalse(timing.dropping)
        assertEquals(30f, requireNotNull(timing.realtimeFps), 0.1f)
        assertTrue(timing.belowTimeline(60f))
        assertFalse(timing.belowTimeline(30f))
    }

    @Test
    fun aStallLongerThanAFrameCountsEveryMissedFrame() {
        val timing = measureFrameTiming(listOf(0L, 33L, 67L, 200L), previewFps = 30f)
        assertEquals(3, timing.droppedFrames)
        assertTrue(timing.dropping)
    }
}
