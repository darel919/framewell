package app.framewell.ui.update

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.device.Release
import app.framewell.device.UpdateChecker
import app.framewell.device.installedVersionName
import app.framewell.editor.EditorViewModel
import app.framewell.ui.feedback.openExternal
import app.framewell.ui.settings.isNewerVersion
import java.io.IOException
import kotlinx.serialization.SerializationException

@Composable
fun UpdatePrompt(editor: EditorViewModel) {
    val context = LocalContext.current
    var tag by rememberSaveable { mutableStateOf<String?>(null) }
    var downloadUrl by rememberSaveable { mutableStateOf<String?>(null) }
    LaunchedEffect(Unit) {
        val release = newerRelease(context) ?: return@LaunchedEffect
        downloadUrl = release.apkUrl ?: release.url
        tag = release.tag
    }
    val offered = tag ?: return
    AlertDialog(
        onDismissRequest = { tag = null },
        title = { Text(stringResource(R.string.update_title)) },
        text = { Text(stringResource(R.string.update_prompt_body, offered)) },
        confirmButton = {
            TextButton(onClick = {
                tag = null
                downloadUrl?.let { openExternal(context, editor, Intent(Intent.ACTION_VIEW, Uri.parse(it))) }
            }) { Text(stringResource(R.string.update_download)) }
        },
        dismissButton = {
            TextButton(onClick = { tag = null }) { Text(stringResource(R.string.update_later)) }
        },
    )
}

private suspend fun newerRelease(context: Context): Release? {
    val schedule = UpdateSchedule(context)
    val now = System.currentTimeMillis()
    if (!schedule.isDue(now)) return null
    val latest = try {
        UpdateChecker.latest()
    } catch (error: IOException) {
        return null
    } catch (error: SerializationException) {
        return null
    }
    schedule.markChecked(now)
    return latest?.takeIf { isNewerVersion(it.tag, installedVersionName(context)) }
}
