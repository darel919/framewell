package app.framewell.export

import app.framewell.device.Pressure
import app.framewell.device.PressureLevel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class PressureGateTest {
    @Test
    fun criticalPressurePausesAtTheCheckpointAndResumesWhenItDrops() {
        runBlocking {
            val pressure = MutableStateFlow(pressureAt(PressureLevel.Pause))
            val events = mutableListOf<String>()
            val reports = mutableListOf<ExportState>()
            val gate = PressureGate(pressure, pauseReason = "paused", onPause = { events += "pause" }, onResume = { events += "resume" })

            val waiting = launch { gate.awaitClear { state -> reports += state } }
            yield()
            assertEquals(listOf("pause"), events)
            assertTrue(reports.single() is ExportState.Paused)

            pressure.value = pressureAt(PressureLevel.Nominal)
            waiting.join()
            assertEquals(listOf("pause", "resume"), events)
        }
    }

    @Test
    fun elevatedPressureBelowCriticalNeverPausesTheExport() {
        runBlocking {
            val gate = PressureGate(
                MutableStateFlow(pressureAt(PressureLevel.Reduce)),
                pauseReason = "paused",
                onPause = { error("The export paused below critical pressure.") },
                onResume = {},
            )
            gate.awaitClear { error("A pause was reported below critical pressure.") }
        }
    }

    private fun pressureAt(level: PressureLevel): Pressure = Pressure.Unmeasured.copy(level = level)
}
