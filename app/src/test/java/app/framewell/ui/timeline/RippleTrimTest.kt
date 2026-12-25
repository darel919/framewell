package app.framewell.ui.timeline

import app.framewell.engine.ClipMove
import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.engine.TrimMode
import app.framewell.model.Clip
import app.framewell.model.Marker
import app.framewell.model.Project
import app.framewell.model.Track
import org.junit.Assert.assertEquals
import org.junit.Test

class RippleTrimTest {
    @Test
    fun laterLinkedClipsOnOtherTracksAndMarkersFollowTheRippleTrim() {
        val video = Track(
            id = "v",
            clips = listOf(
                Clip(id = "v1", startUs = 0L, durationUs = 2_000_000L),
                Clip(id = "v2", startUs = 2_000_000L, durationUs = 3_000_000L, linkId = "pair"),
            ),
        )
        val audio = Track(
            id = "a",
            clips = listOf(Clip(id = "a2", startUs = 2_000_000L, durationUs = 3_000_000L, linkId = "pair")),
        )
        val project = Project(tracks = listOf(video, audio), markers = listOf(Marker(id = "m", timeUs = 3_000_000L)))

        val commands = trimCommands(project, listOf("v1"), Edge.end, 1_000_000L, TrimMode.ripple)

        assertEquals(
            listOf(
                Command.Trim("v1", Edge.end, 1_000_000L, TrimMode.ripple),
                Command.MoveClips(listOf(ClipMove("a2", "a", 3_000_000L))),
                Command.UpdateMarker(Marker(id = "m", timeUs = 4_000_000L)),
            ),
            commands,
        )
    }
}
