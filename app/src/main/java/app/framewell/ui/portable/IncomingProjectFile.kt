package app.framewell.ui.portable

import android.net.Uri
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.editor.EditorViewModel

@Composable
fun ProjectFileImports(editor: EditorViewModel, incoming: Uri?, onAccepted: () -> Unit) {
    val archives: PortableArchiveViewModel = viewModel()
    val actions = rememberArchiveActions(editor)
    val idle = actions.task.value == null
    LaunchedEffect(incoming, idle) {
        if (incoming != null && idle) {
            archives.importArchive(editor, incoming)
            onAccepted()
        }
    }
    ArchiveProgressDialog(actions.task, actions.cancel)
}
