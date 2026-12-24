package app.framewell.ui.inspector

import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.SecondaryTabRow
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.ui.timeline.KeyframePanel
import app.framewell.ui.viewer.PreviewViewModel

private val SplitInspectorHeight = 560.dp

@Composable
fun InspectorColumn(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    BoxWithConstraints(modifier) {
        if (maxHeight >= SplitInspectorHeight) {
            Column {
                InspectorPanel(editor, Modifier.weight(0.6f))
                KeyframePanel(editor, preview, Modifier.weight(0.4f))
            }
        } else {
            TabbedInspector(editor, preview)
        }
    }
}

@Composable
private fun TabbedInspector(editor: EditorViewModel, preview: PreviewViewModel) {
    var showKeyframes by rememberSaveable { mutableStateOf(false) }
    Column {
        SecondaryTabRow(selectedTabIndex = if (showKeyframes) 1 else 0) {
            Tab(
                selected = !showKeyframes,
                onClick = { showKeyframes = false },
                text = { Text(stringResource(R.string.tab_inspector)) },
            )
            Tab(
                selected = showKeyframes,
                onClick = { showKeyframes = true },
                text = { Text(stringResource(R.string.tab_keyframes)) },
            )
        }
        if (showKeyframes) {
            KeyframePanel(editor, preview, Modifier.weight(1f).fillMaxWidth())
        } else {
            InspectorPanel(editor, Modifier.weight(1f).fillMaxWidth())
        }
    }
}
