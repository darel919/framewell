package app.framewell.ui.settings

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.compose.material3.Button
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.device.Release
import app.framewell.device.UpdateChecker
import app.framewell.device.installedVersionName
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.ui.feedback.launchReporting
import app.framewell.ui.feedback.openExternal

@Composable
fun UpdateSection(editor: EditorViewModel) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var checking by remember { mutableStateOf(false) }
    var newerRelease by remember { mutableStateOf<Release?>(null) }
    SettingsSection(R.string.update_title) {
        Button(
            onClick = {
                scope.launchReporting(context, editor, R.string.update_check_failed) {
                    checking = true
                    try {
                        newerRelease = announceUpdate(context, editor, UpdateChecker.latest())
                    } finally {
                        checking = false
                    }
                }
            },
            enabled = !checking,
        ) {
            Text(stringResource(if (checking) R.string.update_checking else R.string.update_check))
        }
        OutlinedButton(
            onClick = { newerRelease?.let { openRelease(context, editor, it) } },
            enabled = newerRelease != null,
        ) {
            Text(stringResource(R.string.update_open_release))
        }
    }
}

private fun announceUpdate(context: Context, editor: EditorViewModel, latest: Release?): Release? {
    if (latest == null) {
        editor.post(UserMessage.Toast(context.getString(R.string.update_none_published)))
        return null
    }
    return if (isNewerVersion(latest.tag, installedVersionName(context))) {
        editor.post(UserMessage.Toast(context.getString(R.string.update_available, latest.tag)))
        latest
    } else {
        editor.post(UserMessage.Toast(context.getString(R.string.update_up_to_date)))
        null
    }
}

private fun openRelease(context: Context, editor: EditorViewModel, release: Release) {
    openExternal(context, editor, Intent(Intent.ACTION_VIEW, Uri.parse(release.url)))
}
