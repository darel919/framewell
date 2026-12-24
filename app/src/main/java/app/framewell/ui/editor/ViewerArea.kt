package app.framewell.ui.editor

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.editor.EditorViewModel
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.SourceViewer
import app.framewell.ui.viewer.ViewerPanel

@Composable
fun ViewerArea(
    chrome: EditorChrome,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    modifier: Modifier = Modifier,
) {
    Column(modifier) {
        ChoiceChips(
            options = ViewerMode.entries,
            selected = chrome.viewerMode,
            labelOf = { stringResource(it.labelRes) },
            onSelect = { chrome.viewerMode = it },
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
        )
        if (chrome.viewerMode == ViewerMode.Source) {
            SourceViewer(editor, chrome.selectedMediaId, Modifier.weight(1f))
        } else {
            ViewerPanel(editor, preview, onTheatre = { chrome.theatre = true }, modifier = Modifier.weight(1f))
        }
    }
}
