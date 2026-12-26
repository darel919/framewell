package app.framewell.ui.viewer

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.framewell.R

private val StatusMaxWidth = 320.dp

@Composable
internal fun ViewerStatusLine(
    status: ViewerStatus,
    modifier: Modifier = Modifier,
    @StringRes headlineRes: Int? = null,
) {
    val headlineText = headlineRes?.let { stringResource(it) } ?: headline(status)
    val details = detailIds(status).map { stringResource(it) }
    Surface(
        modifier = modifier
            .widthIn(max = StatusMaxWidth)
            .semantics { liveRegion = LiveRegionMode.Polite },
        shape = RoundedCornerShape(6.dp),
        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.85f),
    ) {
        Column(modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)) {
            Text(
                text = headlineText,
                style = MaterialTheme.typography.labelSmall,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.onSurface,
            )
            details.forEach { detail ->
                Text(
                    text = detail,
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurface,
                )
            }
        }
    }
}

@Composable
private fun headline(status: ViewerStatus): String = when {
    status.gradeUnavailable -> stringResource(R.string.viewer_status_grade_unavailable)
    status.master == SequenceMaster.Unresolved -> stringResource(R.string.viewer_status_input_unresolved)
    else -> stringResource(
        R.string.viewer_status_headline,
        stringResource(masterLabel(status.master)),
        stringResource(transformLabel(status.transform)),
    )
}

@StringRes
private fun masterLabel(master: SequenceMaster): Int = when (master) {
    SequenceMaster.Sdr -> R.string.viewer_status_master_sdr
    SequenceMaster.Pq -> R.string.viewer_status_master_pq
    SequenceMaster.Hlg -> R.string.viewer_status_master_hlg
    SequenceMaster.Unresolved -> R.string.viewer_status_input_unresolved
}

@StringRes
private fun transformLabel(transform: ViewingTransform): Int = when (transform) {
    ViewingTransform.Sdr -> R.string.viewer_status_transform_sdr
    ViewingTransform.HdrPreview -> R.string.viewer_status_transform_hdr
    ViewingTransform.Approximate -> R.string.viewer_status_transform_approximate
    ViewingTransform.SdrSimulation -> R.string.viewer_status_transform_simulation
    ViewingTransform.Provisional -> R.string.viewer_status_transform_sdr
    ViewingTransform.Source -> R.string.viewer_status_transform_source
}

private fun detailIds(status: ViewerStatus): List<Int> = buildList {
    if (status.gradeUnavailable) add(R.string.viewer_status_grade_detail)
    when (status.transform) {
        ViewingTransform.Provisional -> add(R.string.viewer_status_unresolved_detail)
        ViewingTransform.HdrPreview -> add(R.string.viewer_status_hdr_detail)
        ViewingTransform.Approximate -> add(R.string.viewer_status_approximate_detail)
        ViewingTransform.Source -> add(R.string.viewer_status_source_detail)
        ViewingTransform.Sdr, ViewingTransform.SdrSimulation -> Unit
    }
    status.reason?.let { add(reasonLabel(it)) }
    if (status.proxy) add(R.string.viewer_status_proxy_detail)
    if (status.gradeLutEightBit) add(R.string.viewer_status_lut_eight_bit_detail)
}

@StringRes
private fun reasonLabel(reason: ViewerReason): Int = when (reason) {
    ViewerReason.HdrClipsMapped -> R.string.viewer_tone_mapped_mixed
    ViewerReason.SdrOutput -> R.string.viewer_status_reason_sdr_output
    ViewerReason.SoftwareRenderer -> R.string.viewer_tone_mapped_software
    ViewerReason.DisplayUnreported -> R.string.viewer_status_reason_display_unreported
    ViewerReason.DisplayNotHdr -> R.string.viewer_status_reason_display_not_hdr
    ViewerReason.WindowNotHdr -> R.string.viewer_status_reason_window
}
