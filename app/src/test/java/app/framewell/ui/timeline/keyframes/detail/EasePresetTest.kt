package app.framewell.ui.timeline.keyframes.detail

import app.framewell.model.Keyframe
import app.framewell.ui.timeline.keyframes.EASING_HOLD
import app.framewell.ui.timeline.keyframes.EaseHandles
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

private const val LINEAR_TOLERANCE = 1e-6f

class EasePresetTest {
    @Test
    fun presetsUseTheCssKeywordCurves() {
        assertEquals(EaseHandles(0.42f, 0f, 1f, 1f), EasePreset.EaseIn.handles)
        assertEquals(EaseHandles(0f, 0f, 0.58f, 1f), EasePreset.EaseOut.handles)
        assertEquals(EaseHandles(0.42f, 0f, 0.58f, 1f), EasePreset.EaseInOut.handles)
        assertEquals(EaseHandles.Linear, EasePreset.Linear.handles)
        assertEquals(2f / 3f, EaseHandles.Linear.inX, LINEAR_TOLERANCE)
    }

    @Test
    fun holdSegmentReportsHoldAndUnmatchedCurvesAreCustom() {
        assertEquals(EasePreset.Hold, EasePreset.of(Keyframe(outEasing = EASING_HOLD), EaseHandles.EaseIn))
        assertEquals(EasePreset.EaseIn, EasePreset.of(Keyframe(), EaseHandles.EaseIn))
        assertNull(EasePreset.of(Keyframe(), EaseHandles(0.1f, 0.2f, 0.3f, 0.4f)))
    }
}
