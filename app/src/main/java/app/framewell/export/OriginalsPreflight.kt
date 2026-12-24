package app.framewell.export

import android.content.ContentResolver
import android.net.Uri
import app.framewell.model.Project
import java.io.IOException

internal class OriginalsPreflight(private val resolver: ContentResolver) {
    fun missing(project: Project): List<String> = neededMediaIds(project).mapNotNull { id -> missingName(project, id) }

    private fun missingName(project: Project, id: String): String? {
        val media = project.mediaById(id) ?: return id
        val available = !media.offline && isReadable(media.uri)
        return if (available) null else media.name.ifBlank { media.uri }
    }

    private fun isReadable(uri: String): Boolean = try {
        resolver.openFileDescriptor(Uri.parse(uri), "r")?.use { true } ?: false
    } catch (unreadable: IOException) {
        false
    } catch (denied: SecurityException) {
        false
    } catch (invalid: IllegalArgumentException) {
        false
    }
}
