package app.framewell.ui.timeline

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import app.framewell.editor.EditorState

@Composable
fun SyncTimelineSelection(state: EditorState, ts: TimelineState) {
    LaunchedEffect(state.view.sequenceId) {
        ts.selectedIds = emptySet()
        ts.rangeMarks = RangeMarks()
    }
    LaunchedEffect(state.selectedClipId) {
        val clipId = state.selectedClipId ?: return@LaunchedEffect
        if (clipId !in ts.selectedIds) ts.selectedIds = expandLinked(state.view, setOf(clipId), ts.linkedSelection)
    }
}
