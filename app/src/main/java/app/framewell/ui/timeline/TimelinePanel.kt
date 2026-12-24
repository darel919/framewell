package app.framewell.ui.timeline

import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.editor.EditorViewModel
import app.framewell.ui.viewer.PreviewViewModel

private val SNAP_DISTANCE = 8.dp

@Composable
fun TimelinePanel(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val context = LocalContext.current.applicationContext
    val state by editor.state.collectAsStateWithLifecycle()
    val ts = rememberTimelineState()
    val snapThresholdPx = with(LocalDensity.current) { SNAP_DISTANCE.toPx() }
    val actions = remember(editor, preview, ts) { TimelineActions(context, editor, preview, ts) }
    val drags = remember(editor, preview, ts, snapThresholdPx) {
        ClipDragController(editor, preview, ts, snapThresholdPx)
    }
    val focus = remember { FocusRequester() }
    LaunchedEffect(editor) { preview.bind(editor) }
    LaunchedEffect(preview, ts) {
        preview.positionUs.collect { timeUs -> if (preview.playing.value) ts.keepVisible(timeUs) }
    }
    LaunchedEffect(state.selectedClipId) {
        val clipId = state.selectedClipId ?: return@LaunchedEffect
        if (clipId !in ts.selectedIds) ts.selectedIds = expandLinked(state.view, setOf(clipId), ts.linkedSelection)
    }
    Column(
        modifier = modifier
            .focusRequester(focus)
            .focusable()
            .onKeyEvent { event ->
                val action = event.toTimelineAction() ?: return@onKeyEvent false
                actions.perform(action)
                true
            }
            .focusOnPress(focus),
    ) {
        TimelineToolbar(state, ts, actions)
        TimelineBody(
            project = state.view,
            selectedTrackId = state.selectedTrackId,
            preview = preview,
            ts = ts,
            actions = actions,
            drags = drags,
            modifier = Modifier.weight(1f),
        )
    }
}

private fun Modifier.focusOnPress(focus: FocusRequester): Modifier = pointerInput(focus) {
    awaitEachGesture {
        awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
        focus.requestFocus()
    }
}
