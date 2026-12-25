package app.framewell.export

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ExportInterruptionTest {
    @Test
    fun timeoutInterruptingAnUnfinishedRunPausesItSoItResumesFromItsCheckpoints() {
        assertEquals(ExportState.Paused(TIMEOUT_REASON), timeoutPauseOf(timedOut = true, pipelineResult = null))
    }

    @Test
    fun timeoutDoesNotReplaceAnOutcomeTheRunAlreadyReached() {
        assertNull(timeoutPauseOf(timedOut = true, pipelineResult = ExportState.Failed("The encoder refused a frame.")))
    }
}
