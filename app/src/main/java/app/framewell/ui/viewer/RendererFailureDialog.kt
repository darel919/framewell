package app.framewell.ui.viewer

import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.window.DialogProperties
import app.framewell.R
import app.framewell.playback.RendererFailure

@Composable
fun RendererFailureDialog(failure: RendererFailure, onRetry: () -> Unit, onSwitch: () -> Unit) {
    AlertDialog(
        onDismissRequest = {},
        properties = DialogProperties(dismissOnBackPress = false, dismissOnClickOutside = false),
        title = { Text(stringResource(R.string.renderer_failed_title, stringResource(rendererLabel(failure.renderer)))) },
        text = { Text(stringResource(R.string.renderer_failed_detail, failure.what)) },
        confirmButton = { TextButton(onClick = onRetry) { Text(stringResource(R.string.renderer_retry)) } },
        dismissButton = if (failure.offersSwitch) switchButton(onSwitch) else null,
    )
}

private fun switchButton(onSwitch: () -> Unit): @Composable () -> Unit = {
    TextButton(onClick = onSwitch) { Text(stringResource(R.string.renderer_switch_software)) }
}
