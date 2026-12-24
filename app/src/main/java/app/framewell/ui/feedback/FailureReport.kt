package app.framewell.ui.feedback

import android.content.Context
import androidx.annotation.StringRes
import app.framewell.FramewellApp
import app.framewell.R
import app.framewell.diagnostics.LogLevel
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

fun reportFailure(
    context: Context,
    editor: EditorViewModel,
    @StringRes title: Int,
    error: Throwable,
    @StringRes nextStep: Int = R.string.failure_next_step_retry,
) {
    val key = context.resources.getResourceEntryName(title)
    (context.applicationContext as FramewellApp).diagnostics.record(LogLevel.ERROR, "ui", "$key: $error")
    val cause = error.message ?: context.getString(R.string.error_unexpected)
    val detail = context.getString(R.string.failure_detail, cause, context.getString(nextStep))
    editor.post(UserMessage.Blocker(context.getString(title), detail))
}

fun CoroutineScope.launchReporting(
    context: Context,
    editor: EditorViewModel,
    @StringRes title: Int,
    block: suspend () -> Unit,
): Job = launch {
    try {
        block()
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        reportFailure(context, editor, title, error)
    }
}
