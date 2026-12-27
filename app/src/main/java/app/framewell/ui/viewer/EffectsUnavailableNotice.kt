package app.framewell.ui.viewer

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
import app.framewell.render.health.UnavailableSpan
import app.framewell.playback.LayerUnavailableSpan

internal fun isEffectsUnavailableAt(spans: List<UnavailableSpan>, playheadUs: Long): Boolean =
    spans.any { playheadUs >= it.startUs && playheadUs < it.endUs }

internal fun isLayerUnavailableAt(spans: List<LayerUnavailableSpan>, playheadUs: Long): Boolean =
    spans.any { playheadUs >= it.startUs && playheadUs < it.endUs }

@Composable
internal fun EffectsUnavailableNotice(modifier: Modifier = Modifier, label: Int = R.string.viewer_effects_unavailable) {
    Surface(
        modifier = modifier.semantics { liveRegion = LiveRegionMode.Polite },
        shape = RoundedCornerShape(6.dp),
        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.85f),
    ) {
        Text(
            text = stringResource(label),
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.error,
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
        )
    }
}

@Composable
internal fun LayerUnavailableNotice(modifier: Modifier = Modifier) {
    Surface(
        modifier = modifier.semantics { liveRegion = LiveRegionMode.Polite },
        shape = RoundedCornerShape(6.dp),
        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.85f),
    ) {
        Text(
            text = stringResource(R.string.viewer_layers_unavailable),
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.error,
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
        )
    }
}
