package app.framewell.audio.analysis

import app.framewell.engine.ClipMove
import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.engine.TrimMode
import app.framewell.model.Clip
import app.framewell.model.Marker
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
    fun trimsALeadingSilenceSoTheClipKeepsItsFadeAndTransition() {
        val plan = planSilenceCuts(listOf(CutTarget(clip, trackLocked = false)), listOf(TimeRange(1_000_000L, 2_000_000L)))

        assertEquals(
            CutPlan.Ready(listOf(Command.Trim("clip-1", Edge.start, 1_000_000L, TrimMode.ripple))),
            plan,
        )
    }

    @Test
    fun movesLinkedClipsOnOtherTracksAndLaterMarkersByTheRemovedTime() {
        val follower = CutFollower(Clip(id = "audio-2", startUs = 10_000_000L), "track-a2", trackLocked = false)

        val plan = planSilenceCuts(
            listOf(CutTarget(clip, trackLocked = false)),
            listOf(TimeRange(2_000_000L, 3_000_000L)),
            listOf(follower),
            listOf(Marker(id = "before", timeUs = 1_500_000L), Marker(id = "after", timeUs = 8_000_000L)),
        ) as CutPlan.Ready

        assertEquals(
            listOf(
                Command.MoveClips(listOf(ClipMove("audio-2", "track-a2", 9_000_000L))),
                Command.UpdateMarker(Marker(id = "after", timeUs = 7_000_000L)),
            ),
            plan.commands.takeLast(2),
        )
    }

    @Test
    fun refusesWhenTheWholeClipIsSilent() {
        val plan = planSilenceCuts(listOf(CutTarget(clip, trackLocked = false)), listOf(TimeRange(1_000_000L, 7_000_000L)))

        assertEquals(CutPlan.Refused(CutRefusal.NothingToKeep), plan)
    }
}
