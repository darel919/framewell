package app.framewell.ui.viewer

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.padding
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
import androidx.compose.ui.unit.dp
import app.framewell.R

@Composable
internal fun PreviewRangeNotice(range: PreviewRange, modifier: Modifier) {
    val text = noticeText(range) ?: return
    Surface(
        modifier = modifier.semantics { liveRegion = LiveRegionMode.Polite },
        shape = RoundedCornerShape(6.dp),
        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.85f),
    ) {
        Text(
            text = stringResource(text),
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
        )
    }
}

@StringRes
private fun noticeText(range: PreviewRange): Int? = when (range) {
    PreviewRange.Sdr, PreviewRange.Hdr -> null
    PreviewRange.ToneMappedMixed -> R.string.viewer_tone_mapped_mixed
    PreviewRange.ToneMappedSoftware -> R.string.viewer_tone_mapped_software
}
