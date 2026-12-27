package app.framewell.ui.export

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.export.ExportService
import app.framewell.export.QueueStatus
import app.framewell.export.QueuedExport
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

internal class QueueActions(
    val retry: (QueuedExport) -> Unit,
    val remove: (QueuedExport) -> Unit,
    val start: () -> Unit,
    val cancelAll: () -> Unit,
)

@Composable
internal fun rememberQueueActions(editor: EditorViewModel): QueueActions {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    return remember(editor, context, scope) {
        QueueActions(
            retry = { job -> scope.runQueueAction(context, editor) { ExportService.retryQueued(context, job.id) } },
            remove = { job -> scope.runQueueAction(context, editor) { ExportService.removeQueued(context, job) } },
            start = { scope.runQueueAction(context, editor) { ExportService.startQueue(context) } },
            cancelAll = { scope.runQueueAction(context, editor) { ExportService.cancelAll(context) } },
        )
    }
}

private fun CoroutineScope.runQueueAction(context: Context, editor: EditorViewModel, action: () -> Unit) {
    launch {
        try {
            withContext(Dispatchers.IO) { action() }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            val title = context.getString(R.string.export_queue_title)
            editor.post(UserMessage.Blocker(title, failure.message ?: context.getString(R.string.export_queue_unreadable)))
        }
    }
}

internal fun LazyListScope.queueItems(jobs: List<QueuedExport>, actions: QueueActions) {
    item(key = "queue-title") {
        Text(stringResource(R.string.export_queue_title), style = MaterialTheme.typography.titleSmall)
    }
    if (jobs.isEmpty()) {
        item(key = "queue-empty") {
            Text(stringResource(R.string.export_queue_empty), style = MaterialTheme.typography.bodyMedium)
        }
        return
    }
    items(jobs, key = { it.id }) { job -> QueueRow(job, actions) }
    item(key = "queue-actions") {
        QueueActionRow(jobs, actions)
    }
}

@Composable
private fun QueueRow(job: QueuedExport, actions: QueueActions) {
    Column(Modifier.fillMaxWidth().padding(vertical = 4.dp)) {
        Text(job.outputName, style = MaterialTheme.typography.bodyLarge)
        Text(kindLabel(job), style = MaterialTheme.typography.bodySmall)
        Text(job.status.label(), style = MaterialTheme.typography.bodyMedium)
        job.reason?.let { reason ->
            val detail = if (job.status == QueueStatus.Blocked) {
                stringResource(R.string.export_queue_blocked_detail, reason)
            } else {
                reason
            }
            Text(detail, style = MaterialTheme.typography.bodySmall)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (job.status == QueueStatus.Failed || job.status == QueueStatus.Blocked) {
                OutlinedButton(onClick = { actions.retry(job) }, modifier = Modifier.heightIn(min = 48.dp)) {
                    Text(stringResource(R.string.export_queue_retry))
                }
            }
            val removeLabel = if (job.status == QueueStatus.Running) R.string.export_queue_cancel else R.string.export_queue_remove
            OutlinedButton(onClick = { actions.remove(job) }, modifier = Modifier.heightIn(min = 48.dp)) {
                Text(stringResource(removeLabel))
            }
        }
    }
}

@Composable
private fun QueueActionRow(jobs: List<QueuedExport>, actions: QueueActions) {
    val running = jobs.any { it.status == QueueStatus.Running }
    val queued = jobs.any { it.status == QueueStatus.Queued }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Button(
            onClick = actions.start,
            enabled = queued && !running,
            modifier = Modifier.weight(1f).heightIn(min = 48.dp),
        ) {
            Text(stringResource(R.string.export_queue_start))
        }
        OutlinedButton(
            onClick = actions.cancelAll,
            enabled = queued || running,
            modifier = Modifier.weight(1f).heightIn(min = 48.dp),
        ) {
            Text(stringResource(R.string.export_queue_cancel_all))
        }
    }
}

@Composable
private fun kindLabel(job: QueuedExport): String {
    val stem = job.stem
    return when {
        stem != null -> stringResource(R.string.export_queue_kind_stem, stem.trackName)
        job.audioOnly -> stringResource(R.string.export_queue_kind_audio)
        else -> stringResource(R.string.export_queue_kind_video)
    }
}

@Composable
private fun QueueStatus.label(): String = stringResource(
    when (this) {
        QueueStatus.Queued -> R.string.export_queue_status_queued
        QueueStatus.Running -> R.string.export_queue_status_running
        QueueStatus.Done -> R.string.export_queue_status_done
        QueueStatus.Failed -> R.string.export_queue_status_failed
        QueueStatus.Blocked -> R.string.export_queue_status_blocked
    },
)
