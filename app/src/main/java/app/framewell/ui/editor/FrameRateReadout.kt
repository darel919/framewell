package app.framewell.ui.editor

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.formatFps

@Composable
fun FrameRateReadout(timelineFps: Float, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val playing by preview.playing.collectAsStateWithLifecycle()
    val realtime by preview.realtimeFps.collectAsStateWithLifecycle()
    val settings by preview.settings.collectAsStateWithLifecycle()
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = stringResource(R.string.viewer_timeline_fps, formatFps(timelineFps)),
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        if (playing) RealtimeText(minOf(timelineFps, settings.rate.fps?.toFloat() ?: timelineFps), realtime)
    }
}

@Composable
private fun RealtimeText(targetFps: Float, realtimeFps: Float) {
    val below = realtimeFps < targetFps - FPS_TOLERANCE
    Text(
        text = stringResource(R.string.viewer_realtime_fps, formatFps(realtimeFps)),
        style = MaterialTheme.typography.labelMedium,
        color = if (below) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurface,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
    )
}

private const val FPS_TOLERANCE = 1.5f
