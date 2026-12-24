package app.framewell.export

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ChunkPlanTest {
    @Test
    fun splitsRangeIntoTenSecondChunksWithShorterTail() {
        val chunks = planChunks(ExportRange(startUs = 2_000_000L, endUs = 27_000_000L))
        assertEquals(
            listOf(
                ChunkSpan(0, 2_000_000L, 12_000_000L),
                ChunkSpan(1, 12_000_000L, 22_000_000L),
                ChunkSpan(2, 22_000_000L, 27_000_000L),
            ),
            chunks,
        )
    }

    @Test
    fun emptyRangeYieldsNoChunks() {
        assertTrue(planChunks(ExportRange(startUs = 5_000_000L, endUs = 5_000_000L)).isEmpty())
    }
}
