package app.framewell.device.response.policy

import app.framewell.device.PressureLevel

internal enum class PressureResponse(val engagesAt: PressureLevel) {
    SlowBackgroundWork(PressureLevel.Warn),
    LowerPreviewStep(PressureLevel.Reduce),
    PauseMlJobs(PressureLevel.Reduce),
    PauseExportAtCheckpoint(PressureLevel.Pause),
}
