package app.framewell.ui.editor

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import app.framewell.editor.EditorViewModel
import app.framewell.ui.captions.CaptionsPanel
import app.framewell.ui.export.ExportScreen
import app.framewell.ui.export.ExportStarter
import app.framewell.ui.grade.ColorPanel
import app.framewell.ui.mix.AudioPanel
import app.framewell.ui.timeline.TimelinePanel
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.ViewerPanel

@Composable
fun WorkspaceContent(
    workspace: Workspace,
    wide: Boolean,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    selectedMediaId: String?,
    onSelectMedia: (String) -> Unit,
    starter: ExportStarter,
) {
    when (workspace) {
        Workspace.Edit -> EditLayout(wide, editor, preview, selectedMediaId, onSelectMedia)
        Workspace.Color -> ViewerWorkspace(wide, editor, preview) { ColorPanel(editor, preview, it) }
        Workspace.Audio -> ViewerWorkspace(wide, editor, preview) { AudioPanel(editor, preview, it) }
        Workspace.Captions -> ViewerWorkspace(wide, editor, preview) { CaptionsPanel(editor, it) }
        Workspace.Export -> ExportScreen(editor, starter, Modifier.fillMaxSize())
    }
}

@Composable
private fun ViewerWorkspace(
    wide: Boolean,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    panel: @Composable (Modifier) -> Unit,
) {
    if (wide) {
        Column(Modifier.fillMaxSize()) {
            Row(Modifier.weight(0.55f)) {
                ViewerPanel(editor, preview, Modifier.weight(1f))
                panel(Modifier.weight(1f))
            }
            TimelinePanel(editor, preview, Modifier.weight(0.45f))
        }
    } else {
        Column(Modifier.fillMaxSize()) {
            ViewerPanel(editor, preview, Modifier.weight(0.45f))
            panel(Modifier.weight(0.55f))
        }
    }
}
