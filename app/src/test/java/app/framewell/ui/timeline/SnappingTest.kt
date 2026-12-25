package app.framewell.ui.timeline

import app.framewell.model.Clip
import app.framewell.model.Marker
import app.framewell.model.Track
import app.framewell.model.timelineProject
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Test

class SnappingTest {
    @Test
    fun snapsToTheNearestPointWithinThresholdOnly() {
        val points = longArrayOf(0L, 5_000_000L, 9_000_000L)

        assertEquals(200_000L, snapDelta(longArrayOf(4_800_000L), points, deltaUs = 0L, thresholdUs = 300_000L))
        assertEquals(0L, snapDelta(longArrayOf(4_800_000L), points, deltaUs = 0L, thresholdUs = 100_000L))
    }

    @Test
    fun dragPointsExcludeTheMovingClipsOwnEdges() {
        val moving = Clip(id = "moving", startUs = 1_000_000L, durationUs = 2_000_000L)
        val other = Clip(id = "other", startUs = 5_000_000L, durationUs = 1_000_000L)
        val project = timelineProject(
            tracks = listOf(Track(id = "v", clips = listOf(moving, other))),
            markers = listOf(Marker(id = "m", timeUs = 3_000_000L)),
        )

        assertArrayEquals(
            longArrayOf(0L, 7_000_000L, 3_000_000L, 5_000_000L, 6_000_000L),
            snapPoints(project, setOf("moving"), playheadUs = 7_000_000L),
        )
    }
}
