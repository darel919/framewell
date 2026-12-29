package app.framewell.ui.settings

import android.content.Context
import android.text.format.Formatter
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.device.storage.CleanupPreferences
import app.framewell.device.CleanupReport
import app.framewell.device.ProxyCandidate
import app.framewell.device.StorageHousekeeper
import app.framewell.device.StorageUsage
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.feedback.ConfirmDialog
import app.framewell.ui.feedback.launchReporting
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@Composable
fun StorageSection(editor: EditorViewModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val model = remember(context, editor, scope) { StorageModel(context.applicationContext, editor, scope) }
    LaunchedEffect(model) { model.refresh() }
    SettingsSection(R.string.storage_title) {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            StorageUsageRows(model.usage)
        }
        Text(stringResource(R.string.storage_unused_label), style = MaterialTheme.typography.labelLarge)
        ChoiceChips(
            options = CleanupPreferences.CHOICES,
            selected = model.unusedDays,
            labelOf = { pluralStringResource(R.plurals.unused_days, it, it) },
            onSelect = { model.selectUnusedDays(it) },
        )
        Button(onClick = { model.clean() }, enabled = !model.cleaning) {
            Text(stringResource(if (model.cleaning) R.string.storage_cleaning else R.string.storage_clean))
        }
    }
    if (model.proxyCandidates.isNotEmpty()) {
        ProxyConfirmation(
            candidates = model.proxyCandidates,
            onConfirm = { model.deleteProxies() },
            onDismiss = { model.dismissProxies() },
        )
    }
}

@Composable
private fun StorageUsageRows(usage: StorageUsage?) {
    val context = LocalContext.current
    val notMeasured = stringResource(R.string.storage_not_measured)
    fun size(bytes: Long?): String = bytes?.let { Formatter.formatShortFileSize(context, it) } ?: notMeasured
    val low = usage?.lowStorage == true
    MetricRow(stringResource(R.string.storage_proxies), size(usage?.proxyBytes))
    MetricRow(stringResource(R.string.storage_thumbnails), size(usage?.let { it.thumbnailBytes + it.waveformBytes }))
    MetricRow(stringResource(R.string.storage_projects), size(usage?.projectBytes))
    MetricRow(stringResource(R.string.storage_export_temp), size(usage?.exportTempBytes))
    MetricRow(
        label = stringResource(if (low) R.string.storage_free_low else R.string.storage_free),
        value = size(usage?.availableBytes),
        valueColor = if (low) MaterialTheme.colorScheme.error else Color.Unspecified,
    )
}

@Composable
private fun ProxyConfirmation(candidates: List<ProxyCandidate>, onConfirm: () -> Unit, onDismiss: () -> Unit) {
    val context = LocalContext.current
    val size = Formatter.formatShortFileSize(context, candidates.sumOf { it.bytes })
    ConfirmDialog(
        title = stringResource(R.string.storage_proxy_confirm_title),
        text = pluralStringResource(R.plurals.storage_proxy_confirm_detail, candidates.size, candidates.size, size),
        confirmLabel = stringResource(R.string.storage_proxy_confirm_action),
        onConfirm = onConfirm,
        onDismiss = onDismiss,
    )
}

private class StorageModel(
    private val appContext: Context,
    private val editor: EditorViewModel,
    private val scope: CoroutineScope,
) {
    private val housekeeper = StorageHousekeeper(appContext)
    private val preferences = CleanupPreferences(appContext)

    var usage by mutableStateOf<StorageUsage?>(null)
        private set
    var unusedDays by mutableIntStateOf(preferences.unusedDays)
        private set
    var proxyCandidates by mutableStateOf<List<ProxyCandidate>>(emptyList())
        private set
    var cleaning by mutableStateOf(false)
        private set

    fun refresh() {
        scope.launchReporting(appContext, editor, R.string.storage_cleanup_failed) { usage = loadUsage() }
    }

    fun selectUnusedDays(days: Int) {
        unusedDays = days
        preferences.unusedDays = days
    }

    fun clean() {
        scope.launchReporting(appContext, editor, R.string.storage_cleanup_failed) {
            cleaning = true
            try {
                val report = withContext(Dispatchers.IO) { housekeeper.clean(unusedDays) }
                usage = loadUsage()
                proxyCandidates = report.proxyCandidates
                editor.post(UserMessage.Toast(cleanupMessage(report)))
            } finally {
                cleaning = false
            }
        }
    }

    fun deleteProxies() {
        val candidates = proxyCandidates
        proxyCandidates = emptyList()
        scope.launchReporting(appContext, editor, R.string.storage_cleanup_failed) {
            val freed = withContext(Dispatchers.IO) { housekeeper.deleteProxies(candidates) }
            usage = loadUsage()
            editor.post(UserMessage.Toast(appContext.getString(R.string.storage_freed, formatSize(freed))))
        }
    }

    fun dismissProxies() {
        proxyCandidates = emptyList()
    }

    private suspend fun loadUsage(): StorageUsage = withContext(Dispatchers.IO) { housekeeper.usage() }

    private fun cleanupMessage(report: CleanupReport): String {
        val freed = appContext.getString(R.string.storage_freed, formatSize(report.deletedBytes))
        if (report.unreadableProjects == 0) return freed
        val skipped = appContext.resources.getQuantityString(
            R.plurals.storage_projects_skipped,
            report.unreadableProjects,
            report.unreadableProjects,
        )
        return "$freed $skipped"
    }

    private fun formatSize(bytes: Long): String = Formatter.formatShortFileSize(appContext, bytes)
}
