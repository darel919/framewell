package app.framewell.ui.export

import android.net.Uri
import android.provider.MediaStore
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.export.ExportService
import app.framewell.export.ExportState
import app.framewell.ui.time.formatElapsed
import kotlin.math.roundToInt

@Composable
fun ExportStatusPanel(
    state: ExportState,
    onCancel: () -> Unit,
    onOpen: (Uri) -> Unit,
    onShare: (Uri) -> Unit,
    modifier: Modifier = Modifier,
) {
    when (state) {
        ExportState.Idle -> Unit
        is ExportState.Running -> RunningStatus(state, onCancel, modifier)
        is ExportState.Paused -> PausedStatus(state, onCancel, modifier)
        is ExportState.Blocked -> BlockedStatus(state.missing, onCancel, modifier)
        is ExportState.Failed -> FailedStatus(state.message, modifier)
        is ExportState.Done -> DoneStatus(state, onOpen, onShare, modifier)
    }
}

@Composable
private fun RunningStatus(state: ExportState.Running, onCancel: () -> Unit, modifier: Modifier) {
    StatusSurface(modifier) {
        StatusTitle(stringResource(R.string.export_running_title))
        LinearProgressIndicator(progress = { state.progress }, modifier = Modifier.fillMaxWidth())
        Text(progressLine(state))
        state.note?.let { note ->
            val announcement = if (state.imageSequence) Modifier.semantics { liveRegion = LiveRegionMode.Polite } else Modifier
            Text(note, modifier = announcement)
        }
        if (state.imageSequence) {
            TextButton(onClick = onCancel, modifier = Modifier.heightIn(min = 48.dp)) {
                Text(stringResource(R.string.export_image_pause))
            }
        } else {
            PressureBadge()
            CancelAction(onCancel)
        }
    }
}

@Composable
private fun PausedStatus(state: ExportState.Paused, onCancel: () -> Unit, modifier: Modifier) {
    StatusSurface(modifier) {
        StatusTitle(stringResource(R.string.export_paused_title))
        Text(state.reason)
        val failure = state.failure
        if (failure == null) {
            ResumeAction()
        } else {
            val context = LocalContext.current
            Text(failure.detail)
            Button(onClick = { ExportService.retry(context) }) { Text(stringResource(R.string.renderer_retry)) }
            if (failure.offersSwitch) {
                OutlinedButton(onClick = { ExportService.retry(context, software = true) }) {
                    Text(stringResource(R.string.renderer_switch_software))
                }
            }
        }
        if (state.imageSequence) {
            DiscardImageAction()
        } else {
            CancelAction(onCancel)
        }
    }
}

@Composable
private fun BlockedStatus(missing: List<String>, onCancel: () -> Unit, modifier: Modifier) {
    StatusSurface(modifier) {
        StatusTitle(stringResource(R.string.export_blocked_title))
        Text(pluralStringResource(R.plurals.export_missing_files, missing.size, missing.size))
        Text(stringResource(R.string.export_blocked_resume_hint))
        Column(Modifier.heightIn(max = MISSING_LIST_MAX_HEIGHT).verticalScroll(rememberScrollState())) {
            missing.forEach { Text(it, style = MaterialTheme.typography.bodySmall) }
        }
        CancelAction(onCancel)
    }
}

@Composable
private fun FailedStatus(message: String, modifier: Modifier) {
    StatusSurface(modifier) {
        StatusTitle(stringResource(R.string.export_failed_title))
        Text(message)
    }
}

@Composable
private fun DoneStatus(state: ExportState.Done, onOpen: (Uri) -> Unit, onShare: (Uri) -> Unit, modifier: Modifier) {
    StatusSurface(modifier) {
        StatusTitle(stringResource(R.string.export_done_title))
        val count = state.frameCount
        if (count != null) {
            Text(stringResource(R.string.export_image_done, count))
        } else {
            state.warning?.let { Text(it) }
            Button(onClick = { onOpen(state.uri) }) { Text(openLabel(state.uri)) }
            OutlinedButton(onClick = { onShare(state.uri) }) { Text(stringResource(R.string.publish_share)) }
        }
    }
}

@Composable
private fun DiscardImageAction() {
    val context = LocalContext.current
    var confirming by remember { mutableStateOf(false) }
    TextButton(onClick = { confirming = true }, modifier = Modifier.heightIn(min = 48.dp)) {
        Text(stringResource(R.string.export_image_discard))
    }
    if (confirming) {
        AlertDialog(
            onDismissRequest = { confirming = false },
            title = { Text(stringResource(R.string.export_image_discard)) },
            text = { Text(stringResource(R.string.export_image_discard_detail)) },
            confirmButton = {
                TextButton(
                    onClick = {
                        confirming = false
                        ExportService.discardImages(context)
                    },
                    modifier = Modifier.heightIn(min = 48.dp),
                ) { Text(stringResource(R.string.export_image_discard)) }
            },
            dismissButton = {
                TextButton(onClick = { confirming = false }, modifier = Modifier.heightIn(min = 48.dp)) {
                    Text(stringResource(R.string.export_image_keep))
                }
            },
        )
    }
}

@Composable
private fun openLabel(uri: Uri): String =
    stringResource(if (uri.authority == MediaStore.AUTHORITY) R.string.publish_open_gallery else R.string.export_open)

@Composable
private fun progressLine(state: ExportState.Running): String {
    val percent = stringResource(R.string.export_progress_percent, (state.progress * PERCENT).roundToInt())
    val eta = state.etaSeconds ?: return percent
    return stringResource(R.string.export_progress_eta, percent, formatElapsed(eta))
}

@Composable
private fun CancelAction(onCancel: () -> Unit) {
    TextButton(onClick = onCancel) { Text(stringResource(R.string.export_cancel)) }
}

@Composable
private fun ResumeAction() {
    val context = LocalContext.current
    Button(onClick = { ExportService.resumePending(context) }, modifier = Modifier.heightIn(min = 48.dp)) { Text(stringResource(R.string.export_resume)) }
}

@Composable
private fun StatusTitle(text: String) {
    Text(
        text = text,
        style = MaterialTheme.typography.titleSmall,
        modifier = Modifier.semantics {
            heading()
            liveRegion = LiveRegionMode.Polite
        },
    )
}

@Composable
private fun StatusSurface(modifier: Modifier, content: @Composable ColumnScope.() -> Unit) {
    Surface(modifier = modifier.fillMaxWidth(), color = MaterialTheme.colorScheme.surfaceContainerHigh) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
            content = content,
        )
    }
}

private val MISSING_LIST_MAX_HEIGHT = 160.dp
private const val PERCENT = 100
