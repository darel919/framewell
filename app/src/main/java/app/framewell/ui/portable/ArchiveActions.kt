package app.framewell.ui.portable

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.editor.EditorViewModel
import app.framewell.library.ProjectSummary
import app.framewell.portable.PROJECT_FILE_EXTENSION
import app.framewell.portable.PROJECT_FILE_MIME
import app.framewell.ui.documents.SaveDocument
import app.framewell.ui.documents.SaveRequest

private const val UNSAFE_NAME_REPLACEMENT = "_"
private const val FALLBACK_NAME = "project"
private val IMPORT_MIME_TYPES = arrayOf(
    PROJECT_FILE_MIME,
    "application/octet-stream",
    "application/zip",
    "application/x-zip-compressed",
)
private val UNSAFE_NAME_CHARACTERS = Regex("""[\\/:*?"<>|\p{Cntrl}]""")

class ArchiveActions(
    val task: State<ArchiveTask?>,
    val importArchive: () -> Unit,
    val exportArchive: (ProjectSummary) -> Unit,
    val cancel: () -> Unit,
)

@Composable
fun rememberArchiveActions(editor: EditorViewModel): ArchiveActions {
    val archives: PortableArchiveViewModel = viewModel()
    val task = archives.task.collectAsStateWithLifecycle()
    var exporting by remember { mutableStateOf<ProjectSummary?>(null) }
    val saveLauncher = rememberLauncherForActivityResult(SaveDocument()) { destination ->
        val project = exporting
        exporting = null
        if (destination != null && project != null) archives.exportArchive(editor, project, destination)
    }
    val openLauncher = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { source ->
        if (source != null) archives.importArchive(editor, source)
    }
    return ArchiveActions(
        task = task,
        importArchive = { openLauncher.launch(IMPORT_MIME_TYPES) },
        exportArchive = { project ->
            exporting = project
            saveLauncher.launch(SaveRequest(archiveFileName(project.name), PROJECT_FILE_MIME))
        },
        cancel = archives::cancel,
    )
}

private fun archiveFileName(projectName: String): String {
    val safe = projectName.replace(UNSAFE_NAME_CHARACTERS, UNSAFE_NAME_REPLACEMENT).trim().ifEmpty { FALLBACK_NAME }
    return "$safe.$PROJECT_FILE_EXTENSION"
}
