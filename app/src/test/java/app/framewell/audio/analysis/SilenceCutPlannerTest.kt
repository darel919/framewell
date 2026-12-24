package app.framewell.audio.analysis

import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.engine.TrimMode
import app.framewell.model.Clip
import org.junit.Assert.assertEquals
import org.junit.Test

class SilenceCutPlannerTest {
    private val clip = Clip(id = "clip-1", startUs = 1_000_000L, durationUs = 6_000_000L)

    @Test
    fun cutsEachSilenceFromTheEndSoLaterTimingStaysValid() {
        val ranges = listOf(TimeRange(2_000_000L, 2_500_000L), TimeRange(4_000_000L, 5_000_000L))

        val plan = planSilenceCuts(listOf(CutTarget(clip, trackLocked = false)), ranges)

        assertEquals(
            CutPlan.Ready(
                listOf(
                    Command.Split("clip-1", 5_000_000L),
                    Command.Trim("clip-1", Edge.end, -1_000_000L, TrimMode.ripple),
                    Command.Split("clip-1", 2_500_000L),
                    Command.Trim("clip-1", Edge.end, -500_000L, TrimMode.ripple),
                ),
            ),
            plan,
        )
    }

    @Test
    fun removesASilenceAtTheClipStartWithRippleRemove() {
        val plan = planSilenceCuts(listOf(CutTarget(clip, trackLocked = false)), listOf(TimeRange(1_000_000L, 2_000_000L)))

        assertEquals(
            CutPlan.Ready(listOf(Command.Split("clip-1", 2_000_000L), Command.RemoveClip("clip-1", ripple = true))),
            plan,
        )
    }

    @Test
    fun refusesWhenTheWholeClipIsSilent() {
        val plan = planSilenceCuts(listOf(CutTarget(clip, trackLocked = false)), listOf(TimeRange(1_000_000L, 7_000_000L)))

        assertEquals(CutPlan.Refused(CutRefusal.NothingToKeep), plan)
    }
}
