package app.framewell.ui.recovery

import android.content.Context
import android.text.format.DateUtils
import android.text.format.Formatter
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.library.ProjectBackup

@Composable
fun BackupRow(backup: ProjectBackup, enabled: Boolean, onRestore: () -> Unit) {
    val context = LocalContext.current
    val time = remember(context, backup.modifiedMs) { backupTime(context, backup.modifiedMs) }
    val size = Formatter.formatShortFileSize(context, backup.sizeBytes)
    val action = stringResource(R.string.recovery_restore_named, time)
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Column(Modifier.weight(1f)) {
            Text(time, style = MaterialTheme.typography.bodyMedium)
            Text(size, style = MaterialTheme.typography.bodySmall)
        }
        OutlinedButton(
            onClick = onRestore,
            enabled = enabled,
            modifier = Modifier.semantics { contentDescription = action },
        ) {
            Text(stringResource(R.string.recovery_restore_action))
        }
    }
}

fun backupTime(context: Context, modifiedMs: Long): String = DateUtils.formatDateTime(
    context,
    modifiedMs,
    DateUtils.FORMAT_SHOW_DATE or DateUtils.FORMAT_SHOW_TIME or DateUtils.FORMAT_ABBREV_ALL,
)
