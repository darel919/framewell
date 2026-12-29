package app.framewell.ui.feedback

import android.content.Context
import app.framewell.R
import app.framewell.editor.UserMessage
import app.framewell.export.ExportState

fun exportFailureMessage(context: Context, state: ExportState): UserMessage.Blocker? = when (state) {
    is ExportState.Failed -> UserMessage.Blocker(
        title = context.getString(R.string.export_failed_title),
        detail = context.getString(R.string.failure_detail, state.message, context.getString(R.string.export_failed_next_step)),
    )
    is ExportState.Blocked -> UserMessage.Blocker(
        title = context.getString(R.string.export_blocked_title),
        detail = blockedDetail(context, state.missing),
    )
    is ExportState.Paused -> if (state.imageSequence && state.held) {
        UserMessage.Blocker(context.getString(R.string.export_paused_title), state.reason)
    } else {
        null
    }
    else -> null
}

private fun blockedDetail(context: Context, missing: List<String>): String {
    val summary = context.resources.getQuantityString(R.plurals.export_missing_files, missing.size, missing.size)
    val hint = context.getString(R.string.export_blocked_resume_hint)
    return listOf(summary, hint, missing.joinToString("\n")).joinToString("\n\n")
}
