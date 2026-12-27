package app.framewell.ui.export

import android.net.Uri
import android.text.format.Formatter
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.engine.CoreException
import app.framewell.export.ImageDepth
import app.framewell.export.ImageSequenceQuote
import app.framewell.export.imageDestination
import app.framewell.export.imageSequenceQuote
import app.framewell.export.imageReleaseHeld
import app.framewell.model.Project
import app.framewell.ui.controls.SwitchRow
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@Composable
internal fun ImageSequenceSettings(project: Project, input: RangeInput, onStart: (ExportRequest) -> Unit) {
    val context = LocalContext.current
    val releaseHeld = remember(context) { imageReleaseHeld(context) }
    var highDepth by rememberSaveable { mutableStateOf(true) }
    var folder by rememberSaveable { mutableStateOf<Uri?>(null) }
    val depth = if (highDepth) ImageDepth.Sixteen else ImageDepth.Eight
    val range = (input as? RangeInput.Span)?.range
    val destination = remember(folder) { folder?.let { selected -> runCatching { imageDestination(selected) } } }
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { selected ->
        if (selected != null) folder = selected
    }
    var quote by remember(project, depth, input) { mutableStateOf<Result<ImageSequenceQuote>?>(null) }
    LaunchedEffect(project, depth, input) {
        if (input !is RangeInput.Invalid) {
            quote = withContext(Dispatchers.Default) {
                try {
                    Result.success(imageSequenceQuote(project, depth, range))
                } catch (failure: CoreException) {
                    Result.failure(failure)
                }
            }
        }
    }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        SwitchRow(stringResource(R.string.export_image_depth_toggle), highDepth) { highDepth = it }
        OutlinedButton(onClick = { picker.launch(folder) }, modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp)) {
            Text(stringResource(R.string.export_image_folder))
        }
        destination?.getOrNull()?.let { Text(it.trimEnd('/')) }
        destination?.exceptionOrNull()?.message?.let { ImageExportReason(it) }
        quote?.getOrNull()?.let { ImageQuote(it, highDepth) }
        quote?.exceptionOrNull()?.message?.let { ImageExportReason(it) }
        if (releaseHeld) ImageExportReason(stringResource(R.string.export_image_release_hold))
        Button(
            onClick = { folder?.let { onStart(ExportRequest.Images(depth, range, it)) } },
            enabled = !releaseHeld && quote?.isSuccess == true && destination?.isSuccess == true,
            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
        ) {
            Text(stringResource(R.string.export_start))
        }
    }
}

@Composable
private fun ImageQuote(quote: ImageSequenceQuote, highDepth: Boolean) {
    val context = LocalContext.current
    val signal = when (quote.signal) {
        "rec709" -> R.string.export_image_rec709
        "rec2100Pq" -> R.string.export_image_pq
        "rec2100Hlg" -> R.string.export_image_hlg
        else -> R.string.export_image_unavailable
    }
    Text(stringResource(R.string.export_image_signal, stringResource(signal), if (highDepth) 16 else 8))
    Text(stringResource(R.string.export_image_geometry, quote.width, quote.height, quote.frames, quote.rate.label))
    Text(stringResource(R.string.export_image_space, Formatter.formatShortFileSize(context, quote.requiredBytes)))
}

@Composable
private fun ImageExportReason(reason: String) {
    Text(reason, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error)
}
