package app.framewell.export

import app.framewell.model.Rate
import org.junit.Assert.assertEquals
import org.junit.Test

class ChunkResumeTest {
    private val spans = planChunks(ExportRange(0L, 30_000_000L), Rate.whole(30))

    @Test
    fun resumeSkipsChunksWithAValidCheckpoint() {
        val recorded = setOf(0, 1)
        assertEquals(listOf(2), spans.withoutCheckpoints { index -> index in recorded }.map { it.index })
    }

    @Test
    fun checkpointRejectedByTheStoreIsRenderedAgain() {
        val trusted = setOf(0, 2)
        assertEquals(listOf(1), spans.withoutCheckpoints { index -> index in trusted }.map { it.index })
    }
}
