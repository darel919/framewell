package app.framewell.export

import android.content.Context
import app.framewell.R
import app.framewell.engine.askCore
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal fun timeoutPauseOf(context: Context, timedOut: Boolean, pipelineResult: ExportState?): ExportState.Paused? {
    val pauses = askCore("export", "timeoutPauses") {
        put("timedOut", timedOut)
        put("pipelineFinished", pipelineResult != null)
    }.jsonPrimitive.boolean
    return if (pauses) ExportState.Paused(context.getString(R.string.export_timeout_paused)) else null
}
