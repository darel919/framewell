package app.framewell.export

import org.junit.Assert.assertEquals
import org.junit.Test

class ExportNotificationTextTest {
    @Test
    fun progressLineShowsPercentEtaAndCurrentStep() {
        val state = running(progress = 0.5f, etaSeconds = 125L, note = "Encoding part 2 of 3")
        assertEquals("50% · 2 min left · Encoding part 2 of 3", progressText(state, percent = 50))
    }

    @Test
    fun etaIsOmittedUntilTheEstimateExists() {
        assertEquals("1%", progressText(running(progress = 0.01f, etaSeconds = null, note = null), percent = 1))
    }

    private fun running(progress: Float, etaSeconds: Long?, note: String?) = ExportState.Running(
        progress = progress,
        etaSeconds = etaSeconds,
        note = note,
        playheadUs = 0L,
        durationUs = 30_000_000L,
    )
}
