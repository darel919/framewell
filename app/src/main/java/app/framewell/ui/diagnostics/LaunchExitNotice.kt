package app.framewell.ui.diagnostics

import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.ui.feedback.ConfirmDialog

@Composable
fun LaunchExitNotice(editor: EditorViewModel) {
    val model: LaunchExitModel = viewModel()
    val notice by model.notice.collectAsStateWithLifecycle()
    notice?.let { current ->
        LaunchExitDialog(
            notice = current,
            onReopen = {
                editor.reopenRecoverable()
                model.dismiss()
            },
            onDismiss = model::dismiss,
        )
    }
}

@Composable
private fun LaunchExitDialog(notice: LaunchNotice, onReopen: () -> Unit, onDismiss: () -> Unit) {
    val title = stringResource(R.string.launch_exit_title)
    val reason = stringResource(R.string.diagnostics_last_exit_untimed, stringResource(causeLabel(notice.cause)))
    val detail = when {
        notice.held -> stringResource(R.string.diagnostics_reopen_detail)
        notice.reopened -> stringResource(R.string.launch_exit_reopened)
        else -> null
    }
    val text = listOfNotNull(reason, detail).joinToString(separator = " ")
    if (notice.held) {
        ConfirmDialog(
            title = title,
            text = text,
            confirmLabel = stringResource(R.string.diagnostics_reopen_project),
            onConfirm = onReopen,
            onDismiss = onDismiss,
        )
    } else {
        AlertDialog(
            onDismissRequest = onDismiss,
            title = { Text(title) },
            text = { Text(text) },
            confirmButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.launch_exit_ok)) } },
        )
    }
}
