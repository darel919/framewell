package app.framewell.export

internal const val TIMEOUT_REASON = "Android paused the background export. Open Framewell to continue."

internal fun timeoutPauseOf(timedOut: Boolean, pipelineResult: ExportState?): ExportState.Paused? =
    if (timedOut && pipelineResult == null) ExportState.Paused(TIMEOUT_REASON) else null
