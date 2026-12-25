package app.framewell.export

import app.framewell.model.Rate
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ChunkPlanTest {
    @Test
    fun splitsRangeIntoTenSecondChunksWithShorterTail() {
        val chunks = planChunks(ExportRange(startUs = 2_000_000L, endUs = 27_000_000L), Rate.whole(30))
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
    fun dropFrameRatesCutChunksOnWholeFrames() {
        val rate = Rate(30_000, 1_001)
        val chunks = planChunks(ExportRange(0L, 25_000_000L), rate)
        assertEquals(listOf(0L, 10_010_000L, 20_020_000L), chunks.map { it.startUs })
        assertEquals(300L, expectedFrames(chunks.first().endUs - chunks.first().startUs, rate))
    }

    @Test
    fun emptyRangeYieldsNoChunks() {
        assertTrue(planChunks(ExportRange(startUs = 5_000_000L, endUs = 5_000_000L), Rate.whole(30)).isEmpty())
    }
}
