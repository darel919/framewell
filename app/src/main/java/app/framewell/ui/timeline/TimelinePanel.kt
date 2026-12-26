package app.framewell.ui.timeline

import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.heightIn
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
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.editor.EditorViewModel
import app.framewell.ui.controls.MIN_TOUCH_TARGET
import app.framewell.ui.settings.SnapFeedbackPreferences
import app.framewell.ui.viewer.PreviewViewModel

private val SNAP_DISTANCE = 8.dp

@Composable
fun TimelinePanel(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val context = LocalContext.current.applicationContext
    val view = LocalView.current
    val state by editor.state.collectAsStateWithLifecycle()
    val ts = rememberTimelineState()
    val snapThresholdPx = with(LocalDensity.current) { SNAP_DISTANCE.toPx() }
    val actions = remember(editor, preview, ts) { TimelineActions(context, editor, preview, ts) }
    val snapFeedback = remember(view, context) { SnapFeedback(view, SnapFeedbackPreferences(context)) }
    val drags = remember(editor, preview, ts, snapThresholdPx, snapFeedback) {
        ClipDragController(editor, preview, ts, snapThresholdPx, snapFeedback)
    }
    val focus = remember { FocusRequester() }
    LaunchedEffect(editor) { preview.bind(editor) }
    ScrubSync(ts, preview, actions)
    SyncTimelineSelection(state, ts)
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
        AttributePasteHost(ts, actions)
    }
}

private fun Modifier.focusOnPress(focus: FocusRequester): Modifier = heightIn(min = MIN_TOUCH_TARGET).pointerInput(focus) {
    awaitEachGesture {
        awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
        focus.requestFocus()
    }
}
