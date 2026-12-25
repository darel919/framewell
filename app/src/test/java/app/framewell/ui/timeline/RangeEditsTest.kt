package app.framewell.ui.timeline

import app.framewell.audio.analysis.TimeRange
import app.framewell.engine.ClipMove
import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.engine.TrimMode
import app.framewell.model.Clip
import app.framewell.model.Marker
import app.framewell.model.Track
import app.framewell.model.timelineProject
import org.junit.Assert.assertEquals
import org.junit.Test

class RangeEditsTest {
    private val range = TimeRange(1_000_000L, 3_000_000L)

    @Test
    fun rippleDeleteCutsEveryUnlockedTrackAndKeepsLinkedClipsAligned() {
        val video = Track(
            id = "v",
            clips = listOf(
                Clip(id = "v1", startUs = 0L, durationUs = 2_000_000L),
                Clip(id = "v2", startUs = 2_000_000L, durationUs = 3_000_000L, linkId = "pair"),
                Clip(id = "v3", startUs = 6_000_000L, durationUs = 2_000_000L),
            ),
        )
        val audio = Track(
            id = "a",
            clips = listOf(
                Clip(id = "a2", startUs = 2_000_000L, durationUs = 3_000_000L, linkId = "pair"),
                Clip(id = "a0", startUs = 6_000_000L, durationUs = 2_000_000L),
            ),
        )
        val markers = listOf(
            Marker(id = "m1", timeUs = 500_000L),
            Marker(id = "m2", timeUs = 2_500_000L),
            Marker(id = "m3", timeUs = 6_000_000L),
        )

        val plan = rangeDeletePlan(timelineProject(listOf(video, audio), markers), range)

        assertEquals(
            RangeDeletePlan.Ready(
                listOf(
                    Command.Trim("v1", Edge.end, -1_000_000L, TrimMode.normal),
                    Command.Trim("v2", Edge.start, 1_000_000L, TrimMode.normal),
                    Command.Trim("a2", Edge.start, 1_000_000L, TrimMode.normal),
                    Command.MoveClips(
                        listOf(
                            ClipMove("v2", "v", 1_000_000L),
                            ClipMove("v3", "v", 4_000_000L),
                            ClipMove("a2", "a", 1_000_000L),
                            ClipMove("a0", "a", 4_000_000L),
                        ),
                    ),
                    Command.UpdateMarker(Marker(id = "m2", timeUs = 1_000_000L)),
                    Command.UpdateMarker(Marker(id = "m3", timeUs = 4_000_000L)),
                ),
            ),
            plan,
        )
    }

    @Test
    fun aClipSpanningTheWholeRangeIsSplitAndRippleTrimmed() {
        val video = Track(
            id = "v",
            clips = listOf(
                Clip(id = "s", startUs = 0L, durationUs = 5_000_000L),
                Clip(id = "f", startUs = 6_000_000L, durationUs = 2_000_000L),
            ),
        )

        val plan = rangeDeletePlan(timelineProject(listOf(video)), range)

        assertEquals(
            RangeDeletePlan.Ready(
                listOf(
                    Command.Split("s", 3_000_000L),
                    Command.Trim("s", Edge.end, -2_000_000L, TrimMode.ripple),
                ),
            ),
            plan,
        )
    }

    @Test
    fun aClipLinkedToALockedTrackRefusesTheRange() {
        val video = Track(id = "v", clips = listOf(Clip(id = "v1", startUs = 0L, durationUs = 2_000_000L, linkId = "pair")))
        val locked = Track(
            id = "a",
            locked = true,
            clips = listOf(Clip(id = "a1", startUs = 0L, durationUs = 2_000_000L, linkId = "pair")),
        )

        val plan = rangeDeletePlan(timelineProject(listOf(video, locked)), range)

        assertEquals(RangeDeletePlan.Refused(RangeRefusal.LockedLink), plan)
    }
}
