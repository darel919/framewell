package app.framewell.ui.captions

import app.framewell.engine.ClipMove
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.Track
import app.framewell.model.timelineProject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class CaptionShiftTest {
    private val first = Clip(id = "a", kind = ClipKind.caption, startUs = 0L, durationUs = 1_000_000L)
    private val second = Clip(id = "b", kind = ClipKind.caption, startUs = 2_000_000L, durationUs = 1_000_000L)
    private val unselected = Clip(id = "c", kind = ClipKind.caption, startUs = 5_000_000L, durationUs = 1_000_000L)

    private fun project(locked: Boolean = false) = timelineProject(
        listOf(Track(id = "cc1", name = "CC1", locked = locked, clips = listOf(first, second, unselected))),
    )

    @Test
    fun selectedCaptionsMoveTogetherWhenTheShiftFits() {
        val plan = planCaptionShift(project(), setOf("a", "b"), 1_000_000L)

        assertEquals(ShiftPlan.Ready(listOf(ClipMove("a", "cc1", 1_000_000L), ClipMove("b", "cc1", 3_000_000L))), plan)
    }

    @Test
    fun shiftThatWouldOverlapAnUnselectedCaptionIsBlocked() {
        assertEquals(ShiftPlan.Blocked(ShiftBlock.Overlap), planCaptionShift(project(), setOf("a"), 2_500_000L))
    }

    @Test
    fun shiftThatWouldStartBeforeZeroIsBlockedInsteadOfClamped() {
        assertEquals(ShiftPlan.Blocked(ShiftBlock.BeforeStart), planCaptionShift(project(), setOf("a"), -1L))
    }

    @Test
    fun lockedTrackBlocksTheWholeShift() {
        val plan = planCaptionShift(project(locked = true), setOf("a", "b"), 1_000_000L)

        assertEquals(ShiftPlan.Blocked(ShiftBlock.Locked("CC1")), plan)
    }

    @Test
    fun amountSignFollowsDirectionAndZeroIsRejected() {
        assertEquals(-1_500_000L, shiftDeltaUs(ShiftDirection.earlier, "1.5"))
        assertNull(shiftDeltaUs(ShiftDirection.later, "0"))
    }
}
