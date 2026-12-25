package app.framewell.export

import app.framewell.model.Rate
import app.framewell.model.Project
import app.framewell.model.Sequence
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ExportGeometryTest {
    private val reels = DeliveryTarget("reels", "Reels")

    @Test
    fun inexactPresetScalesLandscapeSequenceToItsShortEdge() {
        assertEquals(OutputSize(1280, 720), preset(shortEdge = 720, exact = false).outputFor(sequence(1920, 1080)))
    }

    @Test
    fun deliveryPresetMatchingItsAspectOutputsItsShortEdge() {
        val output = preset(shortEdge = 720, exact = true, delivery = reels).outputFor(sequence(1080, 1920))
        assertEquals(OutputSize(720, 1280), output)
    }

    @Test
    fun deliveryPresetRefusesSequencesOfAnotherAspect() {
        assertNull(preset(shortEdge = 720, exact = true, delivery = reels).outputFor(sequence(1920, 1080)))
    }

    private fun preset(shortEdge: Int, exact: Boolean, delivery: DeliveryTarget? = null) = ExportPreset(
        id = "test-$shortEdge",
        label = "Test",
        shortEdge = shortEdge,
        frameRate = Rate.whole(30),
        videoMime = "video/avc",
        videoBitrate = 8_000_000,
        videoBitrateRange = 4_000_000..12_000_000,
        exact = exact,
        delivery = delivery,
    )

    private fun sequence(width: Int, height: Int) = Project(sequences = listOf(Sequence(width = width, height = height)))
}
