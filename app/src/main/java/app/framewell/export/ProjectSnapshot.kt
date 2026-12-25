package app.framewell.export

import app.framewell.engine.ProjectSession
import app.framewell.media.writeAtomically
import app.framewell.model.Project
import java.io.File

internal const val PROJECT_FILE = "project.json"

internal class ProjectSnapshot(val workspace: ExportWorkspace, val sha256: String) {
    fun isIntact(): Boolean = workspace.snapshotProject.isFile && sha256Of(workspace.snapshotProject) == sha256

    suspend fun load(): Project = ProjectSession.open(workspace.snapshotDirectory, Project().name).use { session ->
        session.state.value.project
    }

    companion object {
        fun copy(workspace: ExportWorkspace, source: File) {
            workspace.snapshotProject.writeAtomically { temp -> source.copyTo(temp, overwrite = true) }
        }
    }
}
