package app.framewell.ui.editor

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.framewell.editor.EditorViewModel
import app.framewell.ui.timeline.TimelinePanel
import app.framewell.ui.viewer.PreviewViewModel

internal const val COMPACT_WIDTH_DP = 600
private const val VIEWER_WEIGHT = 0.5f
private const val TIMELINE_WEIGHT = 0.5f
private const val SIDE_PANE_FRACTION = 0.36f
private val SidePaneMaxWidth = 360.dp

internal fun sidePaneWidth(screenWidth: Dp): Dp? =
    if (screenWidth < COMPACT_WIDTH_DP.dp) null else minOf(screenWidth * SIDE_PANE_FRACTION, SidePaneMaxWidth)

@Composable
fun EditLayout(
    compact: Boolean,
    chrome: EditorChrome,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    modifier: Modifier = Modifier,
) {
    if (compact) {
        CompactLayout(chrome, editor, preview, modifier)
    } else {
        Column(modifier.fillMaxSize()) {
            ViewerArea(chrome, editor, preview, Modifier.weight(VIEWER_WEIGHT))
            TimelineSlot(chrome, editor, preview, Modifier.weight(TIMELINE_WEIGHT))
        }
    }
}

@Composable
private fun CompactLayout(
    chrome: EditorChrome,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    modifier: Modifier,
) {
    Column(modifier.fillMaxSize()) {
        Box(Modifier.weight(VIEWER_WEIGHT)) {
            val workspace = chrome.workspace
            if (workspace == null) {
                ViewerArea(chrome, editor, preview, Modifier.fillMaxSize())
            } else {
                WorkspaceSidePane(workspace, chrome, editor, preview, Modifier.fillMaxSize())
            }
        }
        TimelineSlot(chrome, editor, preview, Modifier.weight(TIMELINE_WEIGHT))
    }
}

@Composable
private fun TimelineSlot(
    chrome: EditorChrome,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    modifier: Modifier,
) {
    Box(modifier) {
        TimelinePanel(editor, preview, Modifier.fillMaxSize())
        WorkspaceMenu(onSelect = chrome::open, modifier = Modifier.matchParentSize())
    }
}
