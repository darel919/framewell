package app.framewell.library

import android.content.Context
import java.io.File
import java.util.UUID
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

data class ProjectSummary(val directory: File, val name: String, val modifiedMs: Long)

class ProjectLibrary(context: Context) {
    private val root = File(context.filesDir, "projects")
    private val preferences = context.getSharedPreferences("library", Context.MODE_PRIVATE)

    var lastOpen: File?
        get() = preferences.getString(LAST_OPEN, null)?.let { File(root, it) }?.takeIf { it.isDirectory }
        set(value) = preferences.edit().putString(LAST_OPEN, value?.name).apply()

    suspend fun list(): List<ProjectSummary> = withContext(Dispatchers.IO) {
        root.listFiles().orEmpty()
            .filter { it.isDirectory }
            .map { directory -> summarize(directory) }
            .sortedByDescending { it.modifiedMs }
    }

    fun newDirectory(): File = File(root, UUID.randomUUID().toString())

    private fun summarize(directory: File): ProjectSummary {
        val file = File(directory, "project.json")
        val name = runCatching {
            Json.parseToJsonElement(file.readText()).jsonObject.getValue("project").jsonObject.getValue("name").jsonPrimitive.content
        }.getOrDefault("Recoverable project")
        return ProjectSummary(directory, name, file.lastModified())
    }

    private companion object {
        const val LAST_OPEN = "last_open"
    }
}
