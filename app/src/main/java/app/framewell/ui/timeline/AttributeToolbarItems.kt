package app.framewell.ui.timeline

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.ContentPaste
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.editor.EditorState
import app.framewell.ui.controls.ToolbarItem

@Composable
internal fun attributeItems(state: EditorState, ts: TimelineState, actions: TimelineActions): List<ToolbarItem> = listOf(
    ToolbarItem(
        Icons.Filled.ContentCopy,
        stringResource(R.string.timeline_copy_attributes),
        actions::copyAttributes,
        enabled = state.selectedClip != null,
    ),
    ToolbarItem(
        Icons.Filled.ContentPaste,
        stringResource(R.string.timeline_paste_attributes),
        actions::openPasteAttributes,
        enabled = ts.attributeClipboard != null,
    ),
)
