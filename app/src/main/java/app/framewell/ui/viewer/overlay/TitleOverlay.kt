package app.framewell.ui.viewer.overlay

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.coroutines.delay
import app.framewell.editor.EditorState
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.TrackKind
import app.framewell.ui.viewer.PreviewViewModel

private val TOUCH_TARGET = 48.dp
private const val PENDING_TIMEOUT_MS = 3_000L

private val FRAME_PADDING = 6.dp

@Composable
fun TitleOverlay(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val playhead by preview.positionUs.collectAsStateWithLifecycle()
    var viewport by remember { mutableStateOf(IntSize.Zero) }
    Box(modifier.fillMaxSize().onSizeChanged { viewport = it }) {
        val project = state.view
        val clip = visibleTitle(state, playhead)
        val picture = pictureRect(viewport, project.width, project.height)
        if (clip != null && picture.width > 0f && picture.height > 0f) {
            TitleSelection(editor, clip, picture, project.height)
        }
    }
}

@Composable
private fun TitleSelection(editor: EditorViewModel, clip: Clip, picture: Rect, projectHeight: Int) {
    val controller = remember(editor) { TitleEditController(editor) }
    val committed = clip.text ?: return
    LaunchedEffect(clip.id, committed) { controller.settle(clip.id, committed) }
    val pendingEdit = controller.pending
    LaunchedEffect(pendingEdit) {
        if (pendingEdit != null) {
            delay(PENDING_TIMEOUT_MS)
            controller.expire(pendingEdit)
        }
    }
    val style = controller.displayed(clip.id, committed)
    val text = remember(style.content, style.size, style.bold, picture, projectHeight) {
        TitleTextMetrics.measure(style, picture, projectHeight)
    }
    val density = LocalDensity.current
    val touchPx = with(density) { TOUCH_TARGET.toPx() }
    val box = titleBox(style, picture, text).inflate(with(density) { FRAME_PADDING.toPx() })
    val target = TitleTarget(clip.id, style, box, picture, touchPx)
    val latest = rememberUpdatedState(target)
    val color = MaterialTheme.colorScheme.primary
    Canvas(Modifier.fillMaxSize().titleGestures(controller, latest)) {
        drawTitleFrame(target.box, color)
    }
}

private fun visibleTitle(state: EditorState, playheadUs: Long): Clip? {
    val visible = state.view.tracks
        .filter { it.kind == TrackKind.video && !it.mute && !it.locked }
        .flatMap { track -> track.clips.filter { isTitleAt(it, playheadUs) } }
    return visible.firstOrNull { it.id == state.selectedClipId } ?: visible.lastOrNull()
}

private fun isTitleAt(clip: Clip, playheadUs: Long): Boolean =
    (clip.kind == ClipKind.title || clip.kind == ClipKind.caption) &&
        clip.text != null &&
        playheadUs >= clip.startUs &&
        playheadUs < clip.endUs
