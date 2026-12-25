package app.framewell.device.response.policy

import app.framewell.device.Pressure
import app.framewell.device.PressureLevel
import org.junit.Assert.assertEquals
import org.junit.Test

class PressureResponseTrackerTest {
    @Test
    fun historyKeepsOnlyTheNewestRecordsAndExportsTheirCount() {
        val tracker = PressureResponseTracker(historyCapacity = 2)
        tracker.record(atMs = 1_000L, pressure = pressureAt(PressureLevel.Nominal))
        tracker.record(atMs = 11_000L, pressure = pressureAt(PressureLevel.Reduce))
        tracker.record(atMs = 21_000L, pressure = pressureAt(PressureLevel.Pause))

        assertEquals(listOf(11_000L, 21_000L), tracker.history().map { it.atMs })
        assertEquals("Pressure history: 2 records", tracker.exportHistory().lineSequence().first())
    }

    private fun pressureAt(level: PressureLevel): Pressure =
        Pressure.Unmeasured.copy(level = level)
}
