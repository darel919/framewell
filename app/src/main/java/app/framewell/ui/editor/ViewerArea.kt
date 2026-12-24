package app.framewell.ui.editor

import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.VerticalDivider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.editor.EditorViewModel
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.SourceViewer
import app.framewell.ui.viewer.ViewerPanel

private val SIDE_BY_SIDE_MIN_WIDTH = 720.dp

@Composable
fun ViewerArea(
    chrome: EditorChrome,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    modifier: Modifier = Modifier,
) {
    BoxWithConstraints(modifier) {
        if (maxWidth >= SIDE_BY_SIDE_MIN_WIDTH) {
            SideBySideMonitors(chrome, editor, preview)
        } else {
            TabbedMonitor(chrome, editor, preview)
        }
    }
}

@Composable
private fun SideBySideMonitors(chrome: EditorChrome, editor: EditorViewModel, preview: PreviewViewModel) {
    Row(Modifier.fillMaxSize()) {
        Column(Modifier.weight(1f).fillMaxHeight()) {
            MonitorTitle(ViewerMode.Source)
            SourceMonitorSlot(chrome, editor, preview, Modifier.weight(1f))
        }
        VerticalDivider()
        Column(Modifier.weight(1f).fillMaxHeight()) {
            MonitorTitle(ViewerMode.Program)
            ProgramMonitorSlot(chrome, editor, preview, Modifier.weight(1f))
        }
    }
}

@Composable
private fun TabbedMonitor(chrome: EditorChrome, editor: EditorViewModel, preview: PreviewViewModel) {
    Column(Modifier.fillMaxSize()) {
        ChoiceChips(
            options = ViewerMode.entries,
            selected = chrome.viewerMode,
            labelOf = { stringResource(it.labelRes) },
            onSelect = { chrome.viewerMode = it },
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
        )
        if (chrome.viewerMode == ViewerMode.Source) {
            SourceMonitorSlot(chrome, editor, preview, Modifier.weight(1f))
        } else {
            ProgramMonitorSlot(chrome, editor, preview, Modifier.weight(1f))
        }
    }
}

@Composable
private fun MonitorTitle(mode: ViewerMode) {
    Text(
        text = stringResource(mode.labelRes),
        style = MaterialTheme.typography.labelLarge,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        maxLines = 1,
        modifier = Modifier.padding(horizontal = 12.dp, vertical = 4.dp).semantics { heading() },
    )
}

@Composable
private fun SourceMonitorSlot(
    chrome: EditorChrome,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    modifier: Modifier,
) {
    val programPlaying by preview.playing.collectAsStateWithLifecycle()
    SourceViewer(
        editor = editor,
        mediaId = chrome.selectedMediaId,
        modifier = modifier,
        programPlaying = programPlaying,
        onPlay = preview::pause,
    )
}

@Composable
private fun ProgramMonitorSlot(
    chrome: EditorChrome,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    modifier: Modifier,
) {
    ViewerPanel(editor, preview, onTheatre = { chrome.theatre = true }, modifier = modifier)
}
