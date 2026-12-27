package app.framewell.device.storage

import app.framewell.engine.CoreJson
import app.framewell.model.Project
import java.io.File
import java.io.FileFilter
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.JsonObject

internal data class ProjectUsage(val id: String, val lastUsedMs: Long, val mediaIds: Set<String>?)

internal class ProjectIndex(private val root: File) {
    suspend fun scan(checkpoint: suspend () -> Unit): List<ProjectUsage> =
        root.listFiles(FileFilter { it.isDirectory }).orEmpty().map { directory ->
            checkpoint()
            ProjectUsage(
                id = directory.name,
                lastUsedMs = lastUsedMs(directory),
                mediaIds = readMediaIds(directory),
            )
        }

    private fun lastUsedMs(directory: File): Long =
        (directory.listFiles().orEmpty().asSequence() + directory).maxOf { it.lastModified() }

    private fun readMediaIds(directory: File): Set<String>? {
        val file = File(directory, PROJECT_FILE)
        if (!file.isFile) return null
        return try {
            val envelope = CoreJson.format.parseToJsonElement(file.readText()) as? JsonObject ?: return null
            val project = envelope[PROJECT_FIELD] ?: return null
            CoreJson.format.decodeFromJsonElement(Project.serializer(), project).media.mapTo(HashSet()) { it.id }
        } catch (error: SerializationException) {
            null
        }
    }

    private companion object {
        const val PROJECT_FILE = "project.json"
        const val PROJECT_FIELD = "project"
    }
}
