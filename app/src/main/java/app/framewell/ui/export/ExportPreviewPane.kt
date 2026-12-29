package app.framewell.ui.export

import android.view.SurfaceView
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import app.framewell.R
import app.framewell.export.ExportPreview
import app.framewell.export.ExportState
import app.framewell.ui.time.formatUs
import app.framewell.ui.viewer.InspectionPicture
import app.framewell.ui.viewer.ProxyStatus
import app.framewell.ui.viewer.ViewerStatus
import app.framewell.ui.viewer.ViewerStatusLine

@Composable
internal fun ExportPreviewPane(
    state: ExportState,
    status: ViewerStatus,
    proxyWarning: ProxyStatus?,
    aspectRatio: Float,
    proof: InspectionPicture?,
    proofTimeUs: Long?,
    proofTransfer: String,
    modifier: Modifier = Modifier,
) {
    val running = state as? ExportState.Running
    val held = (state as? ExportState.Paused)?.takeIf { it.held }
    Column(
        modifier = modifier
            .fillMaxWidth()
            .background(MaterialTheme.colorScheme.surfaceContainerLowest)
            .padding(12.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        if (proofTimeUs == null) {
            Text(stringResource(R.string.export_program_preview_title), style = MaterialTheme.typography.labelMedium)
        }
        ViewerStatusLine(
            status,
            headlineRes = held?.let { R.string.export_held_title },
            proxyWarning = proxyWarning,
            headlineOverride = held?.failure?.headline,
        )
        if (proofTimeUs != null) {
            DeliveryProofPreview(proofTimeUs, proofTransfer)
        }
        Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
            when {
                held != null -> ExportHeld(held)
                proof is InspectionPicture.Ready -> Image(
                    bitmap = proof.bitmap.asImageBitmap(),
                    contentDescription = stringResource(R.string.export_proof_preview_title),
                    modifier = Modifier.aspectRatio(aspectRatio),
                )
                proof != null -> Text(
                    stringResource(
                        if (proof == InspectionPicture.Loading) R.string.export_proof_preview_loading
                        else R.string.export_proof_preview_unavailable,
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                )
                running == null -> Text(
                    stringResource(R.string.export_preview_idle),
                    style = MaterialTheme.typography.bodyMedium,
                    textAlign = TextAlign.Center,
                )
                running.imageSequence -> Text(stringResource(R.string.export_image_no_preview), textAlign = TextAlign.Center)
                !running.previewAvailable -> Text(running.note.orEmpty(), textAlign = TextAlign.Center)
                else -> FrameSurface(Modifier.aspectRatio(aspectRatio))
            }
        }
        running?.takeUnless { it.imageSequence }?.let { Playhead(it) }
    }
}

@Composable
private fun DeliveryProofPreview(timeUs: Long, transfer: String) {
    Surface(
        modifier = Modifier
            .fillMaxWidth()
            .semantics { liveRegion = LiveRegionMode.Polite },
        color = MaterialTheme.colorScheme.secondaryContainer,
        contentColor = MaterialTheme.colorScheme.onSecondaryContainer,
    ) {
        Column(
            modifier = Modifier.padding(8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Text(
                stringResource(R.string.export_proof_preview_title),
                style = MaterialTheme.typography.labelLarge,
                fontWeight = FontWeight.SemiBold,
            )
            Text(
                stringResource(
                    when (transfer) {
                        "pq" -> R.string.export_proof_preview_pq
                        "hlg" -> R.string.export_proof_preview_hlg
                        else -> R.string.export_proof_preview_sdr
                    },
                    formatUs(timeUs),
                ),
                style = MaterialTheme.typography.bodySmall,
                textAlign = TextAlign.Center,
            )
        }
    }
}

@Composable
private fun ExportHeld(held: ExportState.Paused) {
    Column(
        modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Text(
            stringResource(R.string.export_held_title),
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.SemiBold,
            textAlign = TextAlign.Center,
        )
        Text(
            held.failure?.detail ?: held.reason,
            style = MaterialTheme.typography.bodyMedium,
            textAlign = TextAlign.Center,
        )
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
