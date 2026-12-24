package app.framewell.ui.diagnostics

import android.text.format.DateUtils
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.diagnostics.ExitCause
import app.framewell.diagnostics.LastExit

@Composable
fun LastExitSummary(lastExit: LastExit?) {
    if (lastExit == null) {
        Text(stringResource(R.string.diagnostics_no_previous), style = MaterialTheme.typography.bodyMedium)
    } else {
        ExitDetails(lastExit)
    }
}

@Composable
private fun ExitDetails(lastExit: LastExit) {
    val context = LocalContext.current
    val cause = stringResource(causeLabel(lastExit.cause))
    val exitedAt = lastExit.exitedAt?.let {
        DateUtils.formatDateTime(context, it, DateUtils.FORMAT_SHOW_DATE or DateUtils.FORMAT_SHOW_TIME)
    }
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(
            text = if (exitedAt == null) {
                stringResource(R.string.diagnostics_last_exit_untimed, cause)
            } else {
                stringResource(R.string.diagnostics_last_exit, cause, exitedAt)
            },
            style = MaterialTheme.typography.bodyMedium,
        )
        if (lastExit.description.isNotBlank()) {
            Text(lastExit.description, style = MaterialTheme.typography.bodySmall, maxLines = 3)
        }
    }
}

@StringRes
private fun causeLabel(cause: ExitCause): Int = when (cause) {
    ExitCause.CLEAN_SHUTDOWN -> R.string.diagnostics_cause_clean
    ExitCause.JAVA_CRASH -> R.string.diagnostics_cause_java_crash
    ExitCause.NATIVE_CRASH -> R.string.diagnostics_cause_native_crash
    ExitCause.ANR -> R.string.diagnostics_cause_anr
    ExitCause.LOW_MEMORY -> R.string.diagnostics_cause_low_memory
    ExitCause.USER_STOPPED -> R.string.diagnostics_cause_user_stopped
    ExitCause.UNKNOWN -> R.string.diagnostics_cause_unknown
}
