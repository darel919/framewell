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
import app.framewell.preview.FrameTiming
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.formatFps

@Composable
fun FrameRateReadout(timelineFps: Float, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val playing by preview.playing.collectAsStateWithLifecycle()
    val timing by preview.frameTiming.collectAsStateWithLifecycle()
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
        if (playing) RealtimeText(timelineFps, timing)
    }
}

@Composable
private fun RealtimeText(targetFps: Float, timing: FrameTiming) {
    val realtimeFps = timing.realtimeFps
    val below = realtimeFps == null || timing.belowTimeline(targetFps)
    Text(
        text = stringResource(R.string.viewer_realtime_fps, formatFps(realtimeFps ?: 0f)),
        style = MaterialTheme.typography.labelMedium,
        color = if (below) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurface,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
    )
}
