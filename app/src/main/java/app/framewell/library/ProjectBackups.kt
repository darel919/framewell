package app.framewell.library

import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long

data class ProjectBackup(val id: Long, val modifiedMs: Long, val sizeBytes: Long)

object ProjectBackups {
    suspend fun list(directory: File): List<ProjectBackup> = withContext(Dispatchers.IO) {
        CoreJson.unwrap(NativeCore.listBackups(directory.absolutePath)).jsonArray.map { entry ->
            val fields = entry.jsonObject
            ProjectBackup(
                id = fields.getValue("id").jsonPrimitive.long,
                modifiedMs = fields.getValue("modifiedMs").jsonPrimitive.long,
                sizeBytes = fields.getValue("sizeBytes").jsonPrimitive.long,
            )
        }
    }

    suspend fun restore(directory: File, backup: ProjectBackup) {
        withContext(Dispatchers.IO) {
            CoreJson.unwrap(NativeCore.restoreBackup(directory.absolutePath, backup.id))
        }
    }
}
