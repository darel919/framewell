package app.framewell.ui.export

import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.export.ExportFailure
import app.framewell.export.ExportService

@Composable
internal fun ExportFailureDialog(failure: ExportFailure) {
    val context = LocalContext.current
    var visible by remember(failure) { mutableStateOf(true) }
    if (!visible) return
    AlertDialog(
        onDismissRequest = { visible = false },
        title = { Text(failure.title) },
        text = { Text(stringResource(R.string.export_renderer_detail, failure.detail)) },
        confirmButton = {
            TextButton(onClick = { ExportService.retry(context) }) {
                Text(stringResource(R.string.renderer_retry))
            }
        },
        dismissButton = if (failure.offersSwitch) {
            {
                TextButton(onClick = { ExportService.retry(context, software = true) }) {
                    Text(stringResource(R.string.renderer_switch_software))
                }
            }
        } else null,
    )
}
