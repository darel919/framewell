package app.framewell.ui.export

import android.view.SurfaceView
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import app.framewell.R
import app.framewell.export.ExportPreview
import app.framewell.export.ExportState
import app.framewell.ui.time.formatUs

@Composable
internal fun ExportPreviewPane(running: ExportState.Running?, aspectRatio: Float, modifier: Modifier = Modifier) {
    Column(
        modifier = modifier
            .fillMaxWidth()
            .background(MaterialTheme.colorScheme.surfaceContainerLowest)
            .padding(12.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
            if (running == null) {
                Text(
                    stringResource(R.string.export_preview_idle),
                    style = MaterialTheme.typography.bodyMedium,
                    textAlign = TextAlign.Center,
                )
            } else if (!running.previewAvailable) {
                Text(running.note.orEmpty(), textAlign = TextAlign.Center)
            } else {
                FrameSurface(Modifier.aspectRatio(aspectRatio))
            }
        }
        running?.let { Playhead(it) }
    }
}

@Composable
private fun FrameSurface(modifier: Modifier) {
    val description = stringResource(R.string.export_preview_description)
    AndroidView(
        factory = { context -> SurfaceView(context).also { view -> ExportPreview.attach(view) } },
        onRelease = { view -> ExportPreview.detach(view) },
        modifier = modifier.semantics { contentDescription = description },
    )
}

@Composable
private fun Playhead(running: ExportState.Running) {
    val fraction = if (running.durationUs > 0) running.playheadUs.toFloat() / running.durationUs else 0f
    Text(
        stringResource(R.string.export_timecode, formatUs(running.playheadUs), formatUs(running.durationUs)),
        style = MaterialTheme.typography.labelLarge,
        maxLines = 1,
        softWrap = false,
    )
    LinearProgressIndicator(progress = { fraction.coerceIn(0f, 1f) }, modifier = Modifier.fillMaxWidth())
}
