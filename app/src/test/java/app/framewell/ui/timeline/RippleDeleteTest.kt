package app.framewell.ui.timeline

import app.framewell.engine.ClipMove
import app.framewell.engine.Command
import app.framewell.model.Clip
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
}
