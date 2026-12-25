package app.framewell.export

import android.content.ContentResolver
import androidx.core.net.toUri
import app.framewell.media.source.SourceReachability
import app.framewell.model.Project
import java.io.IOException

internal fun sourcesNeededBy(project: Project): List<PendingSource> =
    neededMediaIds(project).map { id -> sourceOf(project, id) }

private fun sourceOf(project: Project, id: String): PendingSource {
    val media = project.mediaById(id) ?: return PendingSource(id, id)
    return PendingSource(media.name.ifBlank { media.uri }, media.uri)
}

internal class OriginalsPreflight(private val readable: suspend (String) -> Boolean) {
    suspend fun missing(project: Project): List<PendingSource> =
        neededMediaIds(project).mapNotNull { id -> missingSource(project, id) }

    private suspend fun missingSource(project: Project, id: String): PendingSource? {
        val media = project.mediaById(id) ?: return sourceOf(project, id)
        val available = !media.offline && readable(media.uri)
        return if (available) null else sourceOf(project, id)
    }

    companion object {
        fun forResolver(resolver: ContentResolver): OriginalsPreflight = OriginalsPreflight { uri ->
            SourceReachability.isReadable(uri) { isReadable(resolver, uri) }
        }

        private fun isReadable(resolver: ContentResolver, uri: String): Boolean = try {
            resolver.openFileDescriptor(uri.toUri(), "r")?.use { true } ?: false
        } catch (unreadable: IOException) {
            false
        } catch (denied: SecurityException) {
            false
        } catch (invalid: IllegalArgumentException) {
            false
        }
    }
}
