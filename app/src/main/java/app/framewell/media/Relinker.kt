package app.framewell.media

import android.content.Context
import android.net.Uri
import app.framewell.media.source.EdgeHasher
import app.framewell.media.source.SourceInfo
import app.framewell.media.source.readSourceInfo
import app.framewell.model.Media
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class Relinker(private val context: Context) {
    suspend fun matches(media: Media, uri: Uri): Boolean = withContext(Dispatchers.IO) {
        try {
            val candidate = readSourceInfo(context, uri)
            !candidate.virtual &&
                candidate.hasSameIdentity(media) &&
                EdgeHasher.hash(context, uri, candidate.sizeBytes) == media.edgeHash
        } catch (error: ImportException) {
            false
        }
    }

    private fun SourceInfo.hasSameIdentity(media: Media): Boolean =
        name == media.name && sizeBytes == media.sizeBytes && modifiedMs == media.modifiedMs
}
