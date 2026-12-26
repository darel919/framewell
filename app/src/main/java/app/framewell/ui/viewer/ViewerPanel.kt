package app.framewell.ui.viewer

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.FiberManualRecord
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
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
import app.framewell.ui.viewer.guides.GuideOverlay
import app.framewell.ui.viewer.overlay.TitleOverlay

private val PictureBorderWidth = 1.dp

@Composable
fun ViewerPanel(
    editor: EditorViewModel,
    preview: PreviewViewModel,
    onTheatre: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by editor.state.collectAsStateWithLifecycle()
    val playhead by preview.positionUs.collectAsStateWithLifecycle()
    val frameTiming by preview.frameTiming.collectAsStateWithLifecycle()
    val simplified by preview.simplified.collectAsStateWithLifecycle()
    val unavailable by preview.unavailableSpans.collectAsStateWithLifecycle()
    val guides by preview.guides.collectAsStateWithLifecycle()
    val software by preview.softwareActive.collectAsStateWithLifecycle()
    val failure by preview.rendererFailure.collectAsStateWithLifecycle()
    LaunchedEffect(editor) { preview.bind(editor) }
    val project = state.view
    val range = remember(project, software) { previewRange(project, software) }
    val pictureRatio = pictureAspectRatio(project.width, project.height)
    Column(modifier = modifier.fillMaxSize()) {
        Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
            val pictureModifier = Modifier.align(Alignment.Center).aspectRatio(pictureRatio)
            PreviewPicture(preview, pictureModifier)
            PictureFrame(pictureModifier)
            GuideOverlay(guides, project.width, project.height)
            TitleOverlay(editor = editor, preview = preview, modifier = Modifier.fillMaxSize())
            if (simplified) SimplifiedNotice(Modifier.align(Alignment.TopStart).padding(8.dp))
            PreviewRangeNotice(range, Modifier.align(Alignment.TopStart).padding(8.dp))
            if (software) SoftwareNotice(preview::useProjectRenderer, Modifier.align(Alignment.BottomStart).padding(8.dp))
            if (isEffectsUnavailableAt(unavailable, playhead)) EffectsUnavailableNotice(Modifier.align(Alignment.BottomEnd).padding(8.dp))
            if (frameTiming.dropping) DroppingFramesDot(Modifier.align(Alignment.TopEnd).padding(12.dp))
        }
        ViewerTransport(
            preview = preview,
            timecode = formatTimecode(playhead, project.frameRate),
            onTheatre = onTheatre,
        )
    }
    failure?.let { RendererFailureDialog(it, onRetry = preview::retryRenderer, onSwitch = preview::switchToSoftwareRenderer, onDismiss = preview::dismissRendererFailure) }
}

@Composable
private fun SoftwareNotice(onSwitchBack: () -> Unit, modifier: Modifier) {
    Surface(
        modifier = modifier.semantics { liveRegion = LiveRegionMode.Polite },
        shape = RoundedCornerShape(6.dp),
        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.85f),
    ) {
        Column {
            Text(
                text = stringResource(R.string.renderer_software_notice),
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurface,
                modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
            )
            TextButton(onClick = onSwitchBack) { Text(stringResource(R.string.renderer_use_project)) }
        }
    }
}

@Composable
private fun PictureFrame(modifier: Modifier) {
    Box(modifier.border(PictureBorderWidth, MaterialTheme.colorScheme.outline))
}

@Composable
private fun SimplifiedNotice(modifier: Modifier) {
    Surface(
        modifier = modifier.semantics { liveRegion = LiveRegionMode.Polite },
        shape = RoundedCornerShape(6.dp),
        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.85f),
    ) {
        Text(
            text = stringResource(R.string.viewer_simplified_preview),
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.error,
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
        )
    }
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
