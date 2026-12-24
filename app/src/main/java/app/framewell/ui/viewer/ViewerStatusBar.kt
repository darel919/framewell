package app.framewell.ui.viewer

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R

@Composable
fun ViewerStatusBar(timelineFps: Float, realtimeFps: Float?, modifier: Modifier = Modifier) {
    Row(
        modifier = modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = stringResource(R.string.viewer_timeline_fps, formatFps(timelineFps)),
            style = MaterialTheme.typography.labelLarge,
        )
        if (realtimeFps != null) RealtimeFps(timelineFps = timelineFps, realtimeFps = realtimeFps)
    }
}

@Composable
private fun RealtimeFps(timelineFps: Float, realtimeFps: Float) {
    val below = realtimeFps < timelineFps - FPS_TOLERANCE
    Text(
        text = stringResource(R.string.viewer_realtime_fps, formatFps(realtimeFps)),
        style = MaterialTheme.typography.labelLarge,
        color = if (below) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurface,
    )
}

private const val FPS_TOLERANCE = 1.5f
