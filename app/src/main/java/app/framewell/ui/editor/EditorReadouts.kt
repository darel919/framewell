package app.framewell.ui.editor

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.framewell.editor.EditorState
import app.framewell.editor.EditorViewModel
import app.framewell.ui.sequences.SequenceControl
import app.framewell.ui.viewer.PreviewViewModel

@Composable
fun TitleReadouts(state: EditorState, editor: EditorViewModel, preview: PreviewViewModel) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        ReadoutItems(state, editor, preview)
    }
}

@Composable
fun BarReadouts(
    state: EditorState,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    modifier: Modifier = Modifier,
) {
    FlowRow(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        ReadoutItems(state, editor, preview)
    }
}

@Composable
private fun ReadoutItems(state: EditorState, editor: EditorViewModel, preview: PreviewViewModel) {
    SequenceControl(state, editor, preview.positionUs)
    FrameRateReadout(timelineFps = state.view.frameRate, preview = preview)
    DeviceLoadReadout(timelineFps = state.view.frameRate)
}
