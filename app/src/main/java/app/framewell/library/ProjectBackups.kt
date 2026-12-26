package app.framewell.library

import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer

@Serializable
data class ProjectBackup(val id: Long, val modifiedMs: Long, val sizeBytes: Long)

object ProjectBackups {
    suspend fun list(directory: File): List<ProjectBackup> = withContext(Dispatchers.IO) {
        val entries = CoreJson.unwrap(NativeCore.listBackups(directory.absolutePath))
        CoreJson.format.decodeFromJsonElement(ListSerializer(ProjectBackup.serializer()), entries)
    }

    suspend fun restore(directory: File, backup: ProjectBackup) {
        withContext(Dispatchers.IO) {
            CoreJson.unwrap(NativeCore.restoreBackup(directory.absolutePath, backup.id))
        }
    }
}
