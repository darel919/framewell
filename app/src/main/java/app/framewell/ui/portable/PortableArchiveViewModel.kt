package app.framewell.ui.portable

import android.app.Application
import android.net.Uri
import androidx.annotation.StringRes
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.library.ProjectLibrary
import app.framewell.library.ProjectSummary
import app.framewell.portable.ArchiveException
import app.framewell.portable.ArchiveProgress
import app.framewell.portable.ProjectArchiveExporter
import app.framewell.portable.ProjectArchiveImporter
import app.framewell.ui.feedback.reportFailure
import java.io.IOException
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class ArchiveTask(@StringRes val title: Int, val progress: ArchiveProgress)

class PortableArchiveViewModel(application: Application) : AndroidViewModel(application) {
    private val exporter = ProjectArchiveExporter(application)
    private val importer = ProjectArchiveImporter(application, ProjectLibrary(application))
    private val mutableTask = MutableStateFlow<ArchiveTask?>(null)
    private var running: Job? = null

    val task: StateFlow<ArchiveTask?> = mutableTask.asStateFlow()

    fun exportArchive(editor: EditorViewModel, project: ProjectSummary, destination: Uri) {
        launchTask(editor, R.string.archive_export_title, R.string.archive_export_failed) { onProgress ->
            exporter.exportArchive(project.directory, destination, onProgress)
            editor.post(UserMessage.Toast(getApplication<Application>().getString(R.string.archive_exported)))
        }
    }

    fun importArchive(editor: EditorViewModel, source: Uri) {
        launchTask(editor, R.string.archive_import_title, R.string.archive_import_failed) { onProgress ->
            importer.importArchive(source, onProgress)
            editor.refreshProjects()
            editor.post(UserMessage.Toast(getApplication<Application>().getString(R.string.archive_imported)))
        }
    }

    fun cancel() {
        running?.cancel()
    }

    private fun launchTask(
        editor: EditorViewModel,
        @StringRes title: Int,
        @StringRes failureTitle: Int,
        block: suspend ((ArchiveProgress) -> Unit) -> Unit,
    ) {
        if (running?.isActive == true) return
        running = viewModelScope.launch {
            mutableTask.value = ArchiveTask(title, ArchiveProgress(0L, -1L))
            try {
                block { progress -> mutableTask.update { current -> current?.copy(progress = progress) } }
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                reportFailure(getApplication<Application>(), editor, failureTitle, error.forUser())
            } finally {
                mutableTask.value = null
            }
        }
    }

    private fun Exception.forUser(): Exception = if (this is ArchiveException) {
        IOException(getApplication<Application>().getString(failure.messageRes(), detail.orEmpty()), this)
    } else {
        this
    }
}
