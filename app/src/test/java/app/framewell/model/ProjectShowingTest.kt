package app.framewell.model

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Test

class ProjectShowingTest {
    private val mainTrack = Track(id = "track-main", clips = listOf(Clip(id = "clip-main", durationUs = 1_000_000L)))
    private val editTrack = Track(id = "track-edit", clips = listOf(Clip(id = "clip-edit", startUs = 500_000L, durationUs = 2_000_000L)))
    private val project = Project(
        activeSequenceId = FIRST_SEQUENCE_ID,
        sequences = listOf(
            Sequence(
                id = FIRST_SEQUENCE_ID,
                name = "Sequence 1",
                width = 1920,
                height = 1080,
                tracks = listOf(mainTrack),
                markers = listOf(Marker(id = "marker-main")),
            ),
            Sequence(
                id = "sequence-edit",
                name = "Edit",
                fpsNum = 24,
                fpsDen = 1,
                width = 1080,
                height = 1920,
                tracks = listOf(editTrack),
                markers = listOf(Marker(id = "marker-edit")),
            ),
        ),
    )

    @Test
    fun activeSequenceIsShownAsItself() {
        assertSame(project, project.showing(FIRST_SEQUENCE_ID))
    }

    @Test
    fun storedSequenceBecomesTheActiveTimeline() {
        val shown = checkNotNull(project.showing("sequence-edit"))
        assertEquals("sequence-edit", shown.sequenceId)
        assertEquals("Edit", shown.sequenceName)
        assertEquals(24, shown.fpsNum)
        assertEquals(1080, shown.width)
        assertEquals(1920, shown.height)
        assertEquals(listOf(editTrack), shown.tracks)
        assertEquals(listOf(Marker(id = "marker-edit")), shown.markers)
        assertEquals(2_500_000L, shown.durationUs)
        assertEquals(listOf(FIRST_SEQUENCE_ID, "sequence-edit"), shown.sequences.map { it.id })
        assertEquals(project.tracks, shown.showing(FIRST_SEQUENCE_ID)?.tracks)
    }

    @Test
    fun unknownSequenceIsNotShown() {
        assertNull(project.showing("sequence-missing"))
    }
}
