package app.framewell.ui.recovery

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.library.ProjectBackup
import app.framewell.library.ProjectBackups
import app.framewell.ui.feedback.ConfirmDialog
import app.framewell.ui.feedback.launchReporting
import app.framewell.ui.settings.SettingsSection
import kotlinx.coroutines.CoroutineScope

@Composable
fun RecoverySection(editor: EditorViewModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val model = remember(context, editor, scope) { RecoveryModel(context.applicationContext, editor, scope) }
    var pending by remember { mutableStateOf<ProjectBackup?>(null) }
    LaunchedEffect(model) { model.refresh() }
    SettingsSection(R.string.recovery_title) {
        Text(stringResource(R.string.recovery_detail), style = MaterialTheme.typography.bodyMedium)
        BackupList(model.backups, model.restoring, onRestore = { pending = it })
    }
    pending?.let { backup ->
        RestoreConfirmation(
            backup = backup,
            onConfirm = {
                pending = null
                model.restore(backup)
            },
            onDismiss = { pending = null },
        )
    }
}

@Composable
private fun BackupList(backups: List<ProjectBackup>?, restoring: Boolean, onRestore: (ProjectBackup) -> Unit) {
    when {
        backups == null -> Text(stringResource(R.string.recovery_loading), style = MaterialTheme.typography.bodyMedium)
        backups.isEmpty() -> Text(stringResource(R.string.recovery_empty), style = MaterialTheme.typography.bodyMedium)
        else -> Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            if (restoring) Text(stringResource(R.string.recovery_restoring), style = MaterialTheme.typography.bodyMedium)
            backups.forEach { backup ->
                BackupRow(backup, enabled = !restoring, onRestore = { onRestore(backup) })
            }
        }
    }
}

@Composable
private fun RestoreConfirmation(backup: ProjectBackup, onConfirm: () -> Unit, onDismiss: () -> Unit) {
    val time = backupTime(LocalContext.current, backup.modifiedMs)
    ConfirmDialog(
        title = stringResource(R.string.recovery_restore_title),
        text = stringResource(R.string.recovery_restore_detail, time),
        confirmLabel = stringResource(R.string.recovery_restore_confirm),
        onConfirm = onConfirm,
        onDismiss = onDismiss,
    )
}

private class RecoveryModel(
    private val appContext: Context,
    private val editor: EditorViewModel,
    private val scope: CoroutineScope,
) {
    var backups by mutableStateOf<List<ProjectBackup>?>(null)
        private set
    var restoring by mutableStateOf(false)
        private set

    fun refresh() {
        val directory = editor.state.value.directory ?: return
        scope.launchReporting(appContext, editor, R.string.recovery_list_failed) {
            backups = ProjectBackups.list(directory)
        }
    }

    fun restore(backup: ProjectBackup) {
        val directory = editor.state.value.directory ?: return
        restoring = true
        val job = editor.reopenAfter(directory, R.string.recovery_restore_failed) {
            ProjectBackups.restore(directory, backup)
            editor.post(UserMessage.Toast(appContext.getString(R.string.recovery_restored)))
        }
        job.invokeOnCompletion {
            restoring = false
            refresh()
        }
    }
}
