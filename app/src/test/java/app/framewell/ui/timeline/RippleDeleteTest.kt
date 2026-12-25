package app.framewell.ui.timeline

import app.framewell.engine.ClipMove
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.Marker
import app.framewell.model.Project
import app.framewell.model.Track
import org.junit.Assert.assertEquals
import org.junit.Test

class RippleDeleteTest {
    private val video = Track(
        id = "v",
        clips = listOf(
            Clip(id = "v1", startUs = 0L, durationUs = 2_000_000L),
            Clip(id = "v2", startUs = 2_000_000L, durationUs = 3_000_000L, linkId = "pair"),
        ),
    )
    private val audio = Track(
        id = "a",
        clips = listOf(Clip(id = "a2", startUs = 2_000_000L, durationUs = 3_000_000L, linkId = "pair")),
    )

    @Test
    fun laterLinkedClipsOnOtherTracksFollowTheRipple() {
        val commands = rippleDeleteCommands(Project(tracks = listOf(video, audio)), listOf("v1"))

        assertEquals(
            listOf(Command.RemoveClip("v1", ripple = true), Command.MoveClips(listOf(ClipMove("a2", "a", 0L)))),
            commands,
        )
    }

    @Test
    fun markersShiftByTheUnionOfRemovedRangesAndInsideMarkersMoveToTheCut() {
        val head = Track(
            id = "v",
            clips = listOf(
                Clip(id = "v1", startUs = 0L, durationUs = 2_000_000L, linkId = "head"),
                Clip(id = "v2", startUs = 2_000_000L, durationUs = 3_000_000L),
            ),
        )
        val headAudio = Track(id = "a", clips = listOf(Clip(id = "a1", startUs = 0L, durationUs = 2_000_000L, linkId = "head")))
        val markers = listOf(
            Marker(id = "inside", timeUs = 1_000_000L),
            Marker(id = "after", timeUs = 3_000_000L),
            Marker(id = "far", timeUs = 6_000_000L),
        )

        val commands = rippleDeleteCommands(Project(tracks = listOf(head, headAudio), markers = markers), listOf("v1", "a1"))

        assertEquals(
            listOf(
                Command.RemoveClip("v1", ripple = true),
                Command.RemoveClip("a1", ripple = true),
                Command.UpdateMarker(Marker(id = "inside", timeUs = 0L)),
                Command.UpdateMarker(Marker(id = "after", timeUs = 1_000_000L)),
                Command.UpdateMarker(Marker(id = "far", timeUs = 4_000_000L)),
            ),
            commands,
        )
    }

    @Test
    fun linkedClipsOnTwoEditedTracksStayAligned() {
        val pictures = Track(
            id = "v",
            clips = listOf(
                Clip(id = "v1", startUs = 0L, durationUs = 2_000_000L),
                Clip(id = "v2", startUs = 2_000_000L, durationUs = 3_000_000L, linkId = "pair"),
            ),
        )
        val sound = Track(
            id = "a",
            clips = listOf(
                Clip(id = "a0", startUs = 0L, durationUs = 1_000_000L),
                Clip(id = "a2", startUs = 2_000_000L, durationUs = 3_000_000L, linkId = "pair"),
            ),
        )

        val commands = rippleDeleteCommands(Project(tracks = listOf(pictures, sound)), listOf("v1", "a0"))

        assertEquals(Command.MoveClips(listOf(ClipMove("a2", "a", 0L))), commands.last())
    }
}
