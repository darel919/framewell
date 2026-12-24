package app.framewell.export

import app.framewell.device.Pressure
import app.framewell.device.PressureLevel
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first

internal class PressureGate(
    private val pressure: StateFlow<Pressure>,
    private val wakeLock: WakeLockGuard,
    private val progress: ExportProgress,
) {
    suspend fun awaitClear(report: (ExportState) -> Unit) {
        if (pressure.value.level != PressureLevel.Pause) return
        progress.pauseClock()
        wakeLock.release()
        report(ExportState.Paused(PAUSE_REASON))
        pressure.first { sample -> sample.level != PressureLevel.Pause }
        progress.resumeClock()
        wakeLock.hold()
    }

    private companion object {
        const val PAUSE_REASON = "Paused while the device is under pressure. Resumes automatically."
    }
}
