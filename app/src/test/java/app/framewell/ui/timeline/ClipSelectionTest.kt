package app.framewell.ui.timeline

import app.framewell.model.Clip
import app.framewell.model.Track
import app.framewell.model.TrackKind
import app.framewell.model.timelineProject
import org.junit.Assert.assertEquals
import org.junit.Test

class ClipSelectionTest {
    private val video = Clip(id = "v1", startUs = 0L, durationUs = 2_000_000L, linkId = "pair")
    private val audio = Clip(id = "a1", startUs = 0L, durationUs = 2_000_000L, linkId = "pair")

    @Test
    fun linkedSelectionAddsLinkedPartnersOnlyWhenEnabled() {
        val project = timelineProject(
            listOf(
                Track(id = "v", kind = TrackKind.video, clips = listOf(video)),
                Track(id = "a", kind = TrackKind.audio, clips = listOf(audio)),
            ),
        )

        assertEquals(setOf("v1", "a1"), expandLinked(project, setOf("v1"), linked = true))
        assertEquals(setOf("v1"), expandLinked(project, setOf("v1"), linked = false))
    }

    @Test
    fun lockedTrackClipsAreNotEditableEvenWhenLinked() {
        val project = timelineProject(
            listOf(
                Track(id = "v", kind = TrackKind.video, locked = true, clips = listOf(video)),
                Track(id = "a", kind = TrackKind.audio, clips = listOf(audio)),
            ),
        )

        assertEquals(setOf("a1"), expandEditable(project, setOf("v1"), linked = true))
    }
}
