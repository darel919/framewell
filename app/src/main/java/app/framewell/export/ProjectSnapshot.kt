package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.writeAtomically
import app.framewell.model.Project
import java.io.File
import kotlinx.serialization.json.put

internal const val PROJECT_FILE = "project.json"

internal class ProjectSnapshot(val workspace: ExportWorkspace, val sha256: String) {
    fun isIntact(): Boolean = workspace.snapshotProject.isFile && sha256Of(workspace.snapshotProject) == sha256

    fun load(): Project {
        val reply = askCore("export", "loadSnapshot") { put("path", workspace.snapshotProject.absolutePath) }
        return CoreJson.format.decodeFromJsonElement(Project.serializer(), reply)
    }

    fun loadStem(sequenceId: String, trackId: String): Project {
        val reply = askCore("export", "stemView") {
            put("path", workspace.snapshotProject.absolutePath)
            put("sequenceId", sequenceId)
            put("trackId", trackId)
        }
        return CoreJson.format.decodeFromJsonElement(Project.serializer(), reply)
    }

    companion object {
        fun copy(workspace: ExportWorkspace, source: File) {
            workspace.snapshotProject.writeAtomically { temp -> source.copyTo(temp, overwrite = true) }
        }
    }
}
