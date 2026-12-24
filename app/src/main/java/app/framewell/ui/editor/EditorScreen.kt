package app.framewell.ui.editor

import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Scaffold
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.editor.EditorViewModel
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.export.quickExport
import app.framewell.ui.export.rememberExportStarter
import java.io.File

private val WideWidthThreshold = 840.dp
private val WideHeightThreshold = 520.dp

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
    var workspace by rememberSaveable { mutableStateOf(Workspace.Edit) }
    var selectedMediaId by rememberSaveable { mutableStateOf<String?>(null) }
    Scaffold(
        modifier = modifier.fillMaxSize(),
        topBar = {
            EditorTopBar(
                state = state,
                onClose = { editor.closeProject() },
                onUndo = { editor.undo() },
                onRedo = { editor.redo() },
                onQuickExport = starter.quickExport(),
                onOpenSettings = onOpenSettings,
            )
        },
        bottomBar = { WorkspaceBar(selected = workspace, onSelect = { workspace = it }) },
    ) { padding ->
        BoxWithConstraints(Modifier.fillMaxSize().padding(padding)) {
            WorkspaceContent(
                workspace = workspace,
                wide = maxWidth >= WideWidthThreshold && maxHeight >= WideHeightThreshold && maxWidth > maxHeight,
                editor = editor,
                preview = preview,
                selectedMediaId = selectedMediaId,
                onSelectMedia = { selectedMediaId = it },
                starter = starter,
            )
            OfflineBanner(state, Modifier.align(Alignment.TopCenter))
        }
    }
}
