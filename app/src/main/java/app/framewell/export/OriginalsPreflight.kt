package app.framewell.export

import android.content.ContentResolver
import androidx.core.net.toUri
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.source.SourceReachability
import app.framewell.model.Project
import java.io.IOException
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.put

internal fun sourcesNeededBy(project: Project): List<PendingSource> {
    val data = askCore("export", "neededSources") { putProject(project) }
    return CoreJson.format.decodeFromJsonElement(ListSerializer(PendingSource.serializer()), data)
}

internal class OriginalsPreflight(private val readable: suspend (String) -> Boolean) {
    suspend fun missing(project: Project): List<PendingSource> {
        val readableUris = sourcesNeededBy(project).map(PendingSource::uri).distinct().filter { uri -> readable(uri) }
        val data = askCore("export", "missingSources") {
            putProject(project)
            put("readable", JsonArray(readableUris.map { uri -> JsonPrimitive(uri) }))
        }
        return CoreJson.format.decodeFromJsonElement(ListSerializer(PendingSource.serializer()), data)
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
