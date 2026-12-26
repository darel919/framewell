package app.framewell.export

import app.framewell.device.Pressure
import app.framewell.device.response.policy.PressureResponse
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first

internal class PressureGate(
    private val pressure: StateFlow<Pressure>,
    private val onPause: () -> Unit,
    private val onResume: () -> Unit,
) {
    suspend fun awaitClear(report: (ExportState) -> Unit) {
        if (!holdsCheckpoint(pressure.value)) return
        onPause()
        report(ExportState.Paused(PAUSE_REASON))
        pressure.first { sample -> !holdsCheckpoint(sample) }
        onResume()
    }

    private fun holdsCheckpoint(sample: Pressure): Boolean =
        sample.level >= PressureResponse.PauseExportAtCheckpoint.engagesAt

    private companion object {
        const val PAUSE_REASON = "Paused while the device is under pressure. Resumes automatically."
    }
}
