package app.framewell.playback

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ProgramPolicySnapshotTest {
    @Test
    fun externalSoftwareStatusTracksTheFrameSource() {
        assertFalse(snapshot(ProgramFrameSource.Local).externalSoftware)
        assertTrue(snapshot(ProgramFrameSource.External).externalSoftware)
        assertFalse(snapshot(ProgramFrameSource.None).externalSoftware)
    }

    private fun snapshot(source: ProgramFrameSource) = ProgramPolicySnapshot(
        active = true,
        frameSource = source,
        feedGeneration = 0L,
    )
}
