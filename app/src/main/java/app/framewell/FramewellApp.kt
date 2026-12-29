package app.framewell

import android.app.Application
import app.framewell.device.benchmark.RendererProbes
import app.framewell.device.LaunchBenchmark
import app.framewell.device.response.cache.CacheRelease
import app.framewell.diagnostics.Diagnostics
import app.framewell.diagnostics.ExportPhase
import app.framewell.engine.NativeCore
import app.framewell.export.ExportService
import app.framewell.export.ExportState
import app.framewell.export.FolderTempDocuments
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

class FramewellApp : Application() {
    private val foregroundState = MutableStateFlow(false)
    val foreground: StateFlow<Boolean> = foregroundState.asStateFlow()
    val diagnostics by lazy { Diagnostics(this, this::onForegroundChanged) }

    override fun onCreate() {
        super.onCreate()
        if (Application.getProcessName() != packageName) return
        NativeCore.configureMatting(cacheDir.path)
        diagnostics.start(ExportService.state.map { it.phase() })
        CoroutineScope(SupervisorJob() + Dispatchers.IO).launch {
            runCatching { FolderTempDocuments(this@FramewellApp).removeAbandoned() }
            RendererProbes.start(this@FramewellApp)
            LaunchBenchmark(this@FramewellApp).runIfAllowed()
        }
    }

    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        if (Application.getProcessName() == packageName) CacheRelease.memoryTrimmed(level)
    }

    private fun onForegroundChanged(foreground: Boolean) {
        foregroundState.value = foreground
        if (!foreground) CacheRelease.backgrounded()
    }
}

private fun ExportState.phase(): ExportPhase = when (this) {
    ExportState.Idle -> ExportPhase.IDLE
    is ExportState.Running -> ExportPhase.RUNNING
    is ExportState.Paused -> ExportPhase.PAUSED
    is ExportState.Blocked -> ExportPhase.BLOCKED
    is ExportState.Failed -> ExportPhase.FAILED
    is ExportState.Done -> ExportPhase.DONE
}
