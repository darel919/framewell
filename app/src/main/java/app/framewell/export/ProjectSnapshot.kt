package app.framewell.export

import app.framewell.engine.ProjectSession
import app.framewell.media.writeAtomically
import app.framewell.model.Project

internal const val PROJECT_FILE = "project.json"

internal class ProjectSnapshot(val workspace: ExportWorkspace, val sha256: String) {
    fun isIntact(): Boolean = workspace.snapshotProject.isFile && sha256Of(workspace.snapshotProject) == sha256

    suspend fun load(): Project = ProjectSession.open(workspace.snapshotDirectory, Project().name).use { session ->
        session.state.value.project
    }

    companion object {
        fun write(workspace: ExportWorkspace, bytes: ByteArray) {
            workspace.snapshotProject.writeAtomically { temp -> temp.writeBytes(bytes) }
        }
    }
}
