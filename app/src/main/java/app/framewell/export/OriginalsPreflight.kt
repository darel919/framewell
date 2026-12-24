package app.framewell.export

import android.content.ContentResolver
import android.net.Uri
import app.framewell.model.Project
import java.io.IOException

internal class OriginalsPreflight(private val resolver: ContentResolver) {
    fun missing(project: Project): List<PendingSource> = neededMediaIds(project).mapNotNull { id -> missingSource(project, id) }

    fun stillMissing(sources: List<PendingSource>): List<PendingSource> = sources.filterNot { source -> isReadable(source.uri) }

    private fun missingSource(project: Project, id: String): PendingSource? {
        val media = project.mediaById(id) ?: return PendingSource(id, id)
        val available = !media.offline && isReadable(media.uri)
        return if (available) null else PendingSource(media.name.ifBlank { media.uri }, media.uri)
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
