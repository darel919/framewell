package app.framewell.device

import android.content.Context
import app.framewell.device.benchmark.BenchmarkTrigger
import app.framewell.device.benchmark.BuildIdentity
import app.framewell.device.pressure.BatteryReader
import app.framewell.device.pressure.PressureCore
import app.framewell.device.pressure.PressureSensors
import app.framewell.export.ExportService
import app.framewell.export.ExportState
import kotlinx.coroutines.delay

class LaunchBenchmark(context: Context) {
    private val appContext = context.applicationContext
    private val benchmark = DeviceBenchmark(appContext)

    suspend fun runIfAllowed() {
        val shouldRun = BenchmarkTrigger.shouldRun(
            profile = benchmark.profile(),
            identity = BuildIdentity.of(appContext),
            exporting = ExportService.state.value.isExporting(),
            pressureLevel = settledPressureLevel(),
            battery = BatteryReader(appContext).read(),
        )
        if (shouldRun) benchmark.run()
    }

    private suspend fun settledPressureLevel(): PressureLevel {
        val sensors = PressureSensors(appContext)
        sensors.read()
        delay(CPU_WINDOW_MS)
        return PressureCore.evaluate(sensors.read()).level
    }

    private fun ExportState.isExporting(): Boolean = when (this) {
        ExportState.Idle, is ExportState.Failed, is ExportState.Done -> false
        is ExportState.Running, is ExportState.Paused, is ExportState.Blocked -> true
    }

    private companion object {
        const val CPU_WINDOW_MS = 1_000L
    }
}
