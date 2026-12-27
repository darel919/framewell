package app.framewell.ui.diagnostics

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.diagnostics.DiagnosticsPolicy
import app.framewell.editor.EditorViewModel
import app.framewell.ui.documents.SaveDocument
import app.framewell.ui.documents.SaveRequest
import app.framewell.ui.feedback.ConfirmDialog
import app.framewell.ui.settings.SettingsSection

@Composable
fun DiagnosticsSection(editor: EditorViewModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val model = remember(context, editor, scope) { DiagnosticsModel(context.applicationContext, editor, scope) }
    var confirmClear by remember { mutableStateOf(false) }
    LaunchedEffect(model) { model.load() }
    val saveArchive = rememberLauncherForActivityResult(SaveDocument()) { uri -> uri?.let(model::export) }
    SettingsSection(R.string.diagnostics_title) {
        Text(
            text = stringResource(
                R.string.diagnostics_detail,
                DiagnosticsPolicy.RETENTION_DAYS,
                DiagnosticsPolicy.MAX_LOG_BYTES / BYTES_PER_MEGABYTE,
            ),
            style = MaterialTheme.typography.bodyMedium,
        )
        LastExitSummary(model.lastExit)
        ResourceSummary(model.resources)
        ReopenRecoverable(editor)
        OutlinedButton(onClick = model::runGolden, enabled = !model.goldenRunning) {
            Text(stringResource(if (model.goldenRunning) R.string.diagnostics_golden_running else R.string.diagnostics_golden_run))
        }
        model.goldenReport?.let { Text(it, style = MaterialTheme.typography.bodyMedium) }
        OutlinedButton(onClick = { saveArchive.launch(SaveRequest(ARCHIVE_NAME, MIME_ZIP)) }) {
            Text(stringResource(R.string.diagnostics_export))
        }
        OutlinedButton(onClick = { confirmClear = true }) {
            Text(stringResource(R.string.diagnostics_clear))
        }
    }
    if (confirmClear) {
        ClearLogsDialog(
            onConfirm = {
                confirmClear = false
                model.clear()
            },
            onDismiss = { confirmClear = false },
        )
    }
}

@Composable
private fun ResourceSummary(report: ResourceReport?) {
    val unavailable = stringResource(R.string.diagnostics_resources_unavailable)
    Text(stringResource(R.string.diagnostics_resources_title), style = MaterialTheme.typography.labelMedium)
    val memory = report?.peakResidentBytes?.let { stringResource(R.string.diagnostics_resource_mib, it / BYTES_PER_MEBIBYTE) }
        ?: unavailable
    Text(stringResource(R.string.diagnostics_resource_memory, memory), style = MaterialTheme.typography.bodyMedium)
    val surfaces = report?.concurrentSurfaces?.let { stringResource(R.string.diagnostics_resource_pair, it.current, it.peak) }
        ?: unavailable
    Text(stringResource(R.string.diagnostics_resource_surfaces, surfaces), style = MaterialTheme.typography.bodyMedium)
    val staging = report?.stagingBytes?.let { stringResource(R.string.diagnostics_resource_pair, it.current, it.peak) }
        ?: unavailable
    Text(stringResource(R.string.diagnostics_resource_staging, staging), style = MaterialTheme.typography.bodyMedium)
}

@Composable
private fun ReopenRecoverable(editor: EditorViewModel) {
    val editorState by editor.state.collectAsState()
    if (editorState.recoverableDirectory != null) {
        Text(stringResource(R.string.diagnostics_reopen_detail), style = MaterialTheme.typography.bodyMedium)
        OutlinedButton(onClick = editor::reopenRecoverable) {
            Text(stringResource(R.string.diagnostics_reopen_project))
        }
    }
}

@Composable
private fun ClearLogsDialog(onConfirm: () -> Unit, onDismiss: () -> Unit) {
    ConfirmDialog(
        title = stringResource(R.string.diagnostics_clear_title),
        text = stringResource(R.string.diagnostics_clear_detail),
        confirmLabel = stringResource(R.string.diagnostics_clear_confirm),
        onConfirm = onConfirm,
        onDismiss = onDismiss,
    )
}

private const val BYTES_PER_MEGABYTE = 1024L * 1024
private const val BYTES_PER_MEBIBYTE = 1024.0 * 1024
private const val ARCHIVE_NAME = "framewell-diagnostics.zip"
private const val MIME_ZIP = "application/zip"
