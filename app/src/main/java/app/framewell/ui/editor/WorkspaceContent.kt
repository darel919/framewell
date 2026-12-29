package app.framewell.ui.editor

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SecondaryScrollableTabRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.ui.captions.CaptionsPanel
import app.framewell.ui.effects.EffectsPanel
import app.framewell.ui.grade.ColorPanel
import app.framewell.ui.inspector.InspectorPanel
import app.framewell.ui.mediapool.MediaPoolPanel
import app.framewell.ui.mix.AudioPanel
import app.framewell.ui.timeline.KeyframePanel
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.TipIconButton

@Composable
fun WorkspaceSidePane(
    workspace: Workspace,
    chrome: EditorChrome,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    modifier: Modifier = Modifier,
    insets: WindowInsets = WindowInsets(),
) {
    Surface(modifier = modifier, color = MaterialTheme.colorScheme.surfaceContainerLow) {
        Column(Modifier.windowInsetsPadding(insets)) {
            SidePaneHeader(workspace, chrome)
            Box(Modifier.weight(1f).fillMaxWidth()) {
                SidePaneBody(workspace, chrome, editor, preview)
            }
        }
    }
}

@Composable
private fun SidePaneHeader(workspace: Workspace, chrome: EditorChrome) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        if (workspace == Workspace.Edit) {
            EditTabs(chrome, Modifier.weight(1f))
        } else {
            Text(
                text = stringResource(workspace.labelRes),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.weight(1f).padding(start = 16.dp),
            )
        }
        TipIconButton(
            icon = Icons.Filled.Close,
            label = stringResource(R.string.editor_hide_panel),
            onClick = chrome::hideSidePane,
        )
    }
}

@Composable
private fun EditTabs(chrome: EditorChrome, modifier: Modifier) {
    SecondaryScrollableTabRow(selectedTabIndex = chrome.editTab.ordinal, modifier = modifier, edgePadding = 0.dp) {
        EditTab.entries.forEach { tab ->
            Tab(
                selected = tab == chrome.editTab,
                onClick = { chrome.editTab = tab },
                text = { Text(stringResource(tab.labelRes), maxLines = 1) },
            )
        }
    }
}

@Composable
private fun SidePaneBody(
    workspace: Workspace,
    chrome: EditorChrome,
    editor: EditorViewModel,
    preview: PreviewViewModel,
) {
    val fill = Modifier.fillMaxSize()
    when (workspace) {
        Workspace.Edit -> EditBody(chrome, editor, preview, fill)
        Workspace.Color -> ColorPanel(editor, preview, fill)
        Workspace.Audio -> AudioPanel(editor, preview, fill)
        Workspace.Captions -> CaptionsPanel(editor, preview, fill)
        Workspace.Effects -> EffectsPanel(editor, fill)
    }
}

@Composable
private fun EditBody(
    chrome: EditorChrome,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    modifier: Modifier,
) {
    when (chrome.editTab) {
        EditTab.Media -> MediaPoolPanel(
            editor,
            chrome.selectedMediaId,
            chrome::selectMedia,
            modifier,
            onOpenMedia = { chrome.importing = true },
        )
        EditTab.Inspector -> InspectorPanel(editor, preview, modifier)
        EditTab.Keyframes -> KeyframePanel(editor, preview, modifier)
    }
}
