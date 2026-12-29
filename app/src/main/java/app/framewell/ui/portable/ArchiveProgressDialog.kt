package app.framewell.ui.portable

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.window.DialogProperties
import app.framewell.R
import app.framewell.portable.ArchiveProgress

@Composable
fun ArchiveProgressDialog(task: State<ArchiveTask?>, onCancel: () -> Unit) {
    val current = task.value ?: return
    AlertDialog(
        onDismissRequest = {},
        properties = DialogProperties(dismissOnBackPress = false, dismissOnClickOutside = false),
        title = { Text(stringResource(current.title)) },
        text = { ArchiveProgressBar(current.progress) },
        confirmButton = { TextButton(onClick = onCancel) { Text(stringResource(R.string.action_cancel)) } },
    )
}

@Composable
private fun ArchiveProgressBar(progress: ArchiveProgress) {
    val fraction = progress.fraction
    val modifier = Modifier.fillMaxWidth()
    if (fraction == null) {
        LinearProgressIndicator(modifier = modifier)
    } else {
        LinearProgressIndicator(progress = { fraction }, modifier = modifier)
    }
}
