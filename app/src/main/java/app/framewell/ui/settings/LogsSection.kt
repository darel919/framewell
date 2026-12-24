package app.framewell.ui.settings

import android.content.Context
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import app.framewell.FramewellApp
import app.framewell.R
import app.framewell.device.LogStore
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.ui.documents.SaveDocument
import app.framewell.ui.documents.SaveRequest
import app.framewell.ui.feedback.launchReporting

@Composable
fun LogsSection(editor: EditorViewModel) {
    val context = LocalContext.current
    val savedMessage = stringResource(R.string.logs_saved)
    val scope = rememberCoroutineScope()
    val saveLogs = rememberLauncherForActivityResult(SaveDocument()) { uri ->
        if (uri != null) {
            scope.launchReporting(context, editor, R.string.logs_export_failed) {
                logs(context).export(uri)
                editor.post(UserMessage.Toast(savedMessage))
            }
        }
    }
    SettingsSection(R.string.logs_title) {
        Text(stringResource(R.string.logs_detail), style = MaterialTheme.typography.bodyMedium)
        OutlinedButton(onClick = { saveLogs.launch(SaveRequest(LOG_FILE_NAME, MIME_TEXT)) }) {
            Text(stringResource(R.string.logs_export))
        }
    }
}

private fun logs(context: Context): LogStore = (context.applicationContext as FramewellApp).logs

private const val LOG_FILE_NAME = "framewell-logs.txt"
private const val MIME_TEXT = "text/plain"
