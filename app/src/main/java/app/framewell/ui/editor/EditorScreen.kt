package app.framewell.ui.editor

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Scaffold
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.editor.EditorState
import app.framewell.editor.EditorViewModel
import app.framewell.ui.export.ExportScreen
import app.framewell.ui.export.rememberExportStarter
import app.framewell.ui.media.MediaScreen
import app.framewell.ui.viewer.ExternalProgramMonitor
import app.framewell.ui.viewer.HdrDisplay
import app.framewell.ui.viewer.ProgramMonitorControl
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.TheatreMode
import java.io.File

@Composable
fun EditorScreen(
    editor: EditorViewModel,
    projectDir: File,
    onOpenSettings: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by editor.state.collectAsStateWithLifecycle()
    val preview: PreviewViewModel = viewModel()
    val starter = rememberExportStarter(editor, projectDir, state.view.name)
    val chrome = rememberEditorChrome()
    val display by preview.display.collectAsStateWithLifecycle()
    HdrDisplay(state.view, preview)
    ExternalProgramMonitor(editor, preview) {
        when {
            chrome.exporting -> {
                BackHandler { chrome.exporting = false }
                ExportScreen(
                    editor = editor,
                    starter = starter,
                    onClose = { chrome.exporting = false },
                    display = display,
                    playheadUs = remember { preview.positionUs.value },
                    modifier = modifier.fillMaxSize(),
                )
            }
            chrome.importing -> MediaScreen(
                editor = editor,
                onClose = { chrome.importing = false },
                modifier = modifier.fillMaxSize(),
            )
            chrome.theatre -> TheatreMode(
                editor = editor,
                preview = preview,
                onExit = { chrome.theatre = false },
                modifier = modifier.fillMaxSize(),
            )
            else -> EditorChromeScaffold(state, editor, preview, chrome, onOpenSettings, modifier)
        }
    }
}

@Composable
private fun EditorChromeScaffold(
    state: EditorState,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    chrome: EditorChrome,
    onOpenSettings: () -> Unit,
    modifier: Modifier,
) {
    BoxWithConstraints(modifier.fillMaxSize()) {
        val paneWidth = sidePaneWidth(maxWidth)
        Row(Modifier.fillMaxSize()) {
            EditorColumn(state, editor, preview, chrome, paneWidth == null, onOpenSettings, Modifier.weight(1f))
            val workspace = chrome.workspace
            if (paneWidth != null && workspace != null) {
                WorkspaceSidePane(
                    workspace = workspace,
                    chrome = chrome,
                    editor = editor,
                    preview = preview,
                    modifier = Modifier.width(paneWidth).fillMaxHeight(),
                    insets = WindowInsets.safeDrawing.only(WindowInsetsSides.Vertical + WindowInsetsSides.End),
                )
            }
        }
    }
}

@Composable
private fun EditorColumn(
    state: EditorState,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    chrome: EditorChrome,
    compact: Boolean,
    onOpenSettings: () -> Unit,
    modifier: Modifier,
) {
    Scaffold(
        modifier = modifier.fillMaxHeight(),
        topBar = {
            Column {
                EditorTopBar(
                    state = state,
                    editor = editor,
                    preview = preview,
                    compact = compact,
                    onClose = { editor.closeProject() },
                    onUndo = { editor.undo() },
                    onRedo = { editor.redo() },
                    onExport = { chrome.exporting = true },
                    onOpenSettings = onOpenSettings,
                )
                ProgramMonitorControl()
                if (compact) BarReadouts(state, editor, preview, Modifier.padding(horizontal = 12.dp, vertical = 4.dp))
            }
        },
    ) { padding ->
        Box(Modifier.fillMaxSize().padding(padding)) {
            EditLayout(compact = compact, chrome = chrome, editor = editor, preview = preview)
            StatusBanners(state, Modifier.align(Alignment.TopCenter))
        }
    }
}

@Composable
private fun StatusBanners(state: EditorState, modifier: Modifier) {
    Column(
        modifier = modifier.padding(12.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        if (state.session.readOnly) ReadOnlyBanner()
        OfflineBanner(state)
    }
}
