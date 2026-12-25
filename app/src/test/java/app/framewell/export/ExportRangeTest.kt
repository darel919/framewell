package app.framewell.export

import app.framewell.model.Rate
import org.junit.Assert.assertEquals
import org.junit.Test

class ExportRangeTest {
    @Test
    fun snapsStartAndEndToFrameBoundariesOfTheHalfOpenRange() {
        val snapped = ExportRange(startUs = 10_000L, endUs = 1_010_000L)
            .snappedTo(Rate.whole(30), 2_000_000L)
        assertEquals(ExportRange(startUs = 33_333L, endUs = 1_033_333L), snapped)
    }

    @Test
    fun endIsClampedToSequenceDuration() {
        val snapped = ExportRange(startUs = 0L, endUs = 5_000_000L)
            .snappedTo(Rate.whole(30), 2_000_000L)
        assertEquals(ExportRange(startUs = 0L, endUs = 2_000_000L), snapped)
    }
}
