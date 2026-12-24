package app.framewell.export

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class CheckpointStoreTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun unchangedRecordedChunkIsKeptOnResume() {
        val workspace = workspace()
        workspace.chunk(0).writeText("frame data")
        CheckpointStore(workspace).recordChunk(0)
        assertTrue(CheckpointStore(workspace).hasChunk(0))
    }

    @Test
    fun chunkWithSameSizeButDifferentBytesIsRejectedOnResume() {
        val workspace = workspace()
        workspace.chunk(0).writeText("frame data")
        CheckpointStore(workspace).recordChunk(0)
        workspace.chunk(0).writeText("frame dbta")
        assertFalse(CheckpointStore(workspace).hasChunk(0))
    }

    @Test
    fun chunkIsRejectedWhenTheSourcesChanged() {
        val workspace = workspace()
        workspace.chunk(0).writeText("frame data")
        CheckpointStore(workspace, "first").recordChunk(0)
        assertFalse(CheckpointStore(workspace, "second").hasChunk(0))
    }

    private fun workspace(): ExportWorkspace =
        ExportWorkspace(folder.root, "checkpoint-test").also { it.directory.mkdirs() }
}