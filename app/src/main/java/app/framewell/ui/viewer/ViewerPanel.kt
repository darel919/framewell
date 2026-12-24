package app.framewell.ui.viewer

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.FiberManualRecord
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel

@Composable
fun ViewerPanel(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val playhead by preview.positionUs.collectAsStateWithLifecycle()
    val realtime by preview.realtimeFps.collectAsStateWithLifecycle()
    val playing by preview.playing.collectAsStateWithLifecycle()
    val dropping by preview.droppingFrames.collectAsStateWithLifecycle()
    val simplified by preview.simplified.collectAsStateWithLifecycle()
    val player by preview.activePlayer.collectAsStateWithLifecycle()
    LaunchedEffect(editor) { preview.bind(editor) }
    val project = state.view
    Column(modifier = modifier.fillMaxSize()) {
        ViewerStatusBar(timelineFps = project.frameRate, realtimeFps = realtime.takeIf { playing })
        if (simplified) SimplifiedNotice()
        Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
            PlayerSurface(player = player, modifier = Modifier.fillMaxSize())
            if (dropping) DroppingFramesDot(Modifier.align(Alignment.TopEnd).padding(12.dp))
        }
        ViewerTransport(preview = preview, timecode = formatTimecode(playhead, project.frameRate))
    }
}

@Composable
private fun SimplifiedNotice() {
    Text(
        text = stringResource(R.string.viewer_simplified_preview),
        style = MaterialTheme.typography.labelMedium,
        color = MaterialTheme.colorScheme.error,
        modifier = Modifier.padding(horizontal = 12.dp).semantics { liveRegion = LiveRegionMode.Polite },
    )
}

@Composable
private fun DroppingFramesDot(modifier: Modifier) {
    Icon(
        imageVector = Icons.Filled.FiberManualRecord,
        contentDescription = stringResource(R.string.viewer_dropping_frames),
        tint = MaterialTheme.colorScheme.error,
        modifier = modifier.size(16.dp),
    )
}
