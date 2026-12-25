package app.framewell.export

import app.framewell.engine.askCore
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal const val TIMEOUT_REASON = "Android paused the background export. Open Framewell to continue."

internal fun timeoutPauseOf(timedOut: Boolean, pipelineResult: ExportState?): ExportState.Paused? {
    val pauses = askCore("export", "timeoutPauses") {
        put("timedOut", timedOut)
        put("pipelineFinished", pipelineResult != null)
    }.jsonPrimitive.boolean
    return if (pauses) ExportState.Paused(TIMEOUT_REASON) else null
}
