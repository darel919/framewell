package app.framewell.ui.timeline.keyframes

import app.framewell.model.Keyframe
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class KeyframeEditsTest {
    private val keys = listOf(
        Keyframe(timeUs = 0L, value = 0f),
        Keyframe(timeUs = 1_000L, value = 1f),
        Keyframe(timeUs = 2_000L, value = 2f),
    )

    @Test
    fun presetAppliesToEverySelectedSegmentAndSkipsTheLastKey() {
        val eased = keys.withEase(listOf(0, 1, 2), EaseHandles.EaseIn)

        assertEquals(EaseHandles.EaseIn, eased.easeOf(0))
        assertEquals(EaseHandles.EaseIn, eased.easeOf(1))
        assertEquals(0f, eased[2].outX, 0f)
        assertEquals(0f, eased[2].outY, 0f)
    }

    @Test
    fun holdIsStoredOnTheSegmentStartAndAPresetClearsIt() {
        val held = keys.withHold(listOf(0, 2))

        assertTrue(held[0].holds())
        assertFalse(held[1].holds())
        assertFalse(held[2].holds())

        val restored = held.withEase(listOf(0), EaseHandles.Linear)
        assertFalse(restored[0].holds())
        assertEquals(EaseHandles.Linear, restored.easeOf(0))
    }
}
