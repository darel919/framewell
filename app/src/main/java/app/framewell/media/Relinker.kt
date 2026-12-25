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
            candidate.isSameSourceAs(media) { EdgeHasher.hash(context, uri, candidate.sizeBytes) }
        } catch (error: ImportException) {
            false
        }
    }
}

internal fun SourceInfo.isSameSourceAs(media: Media, contentHash: () -> String): Boolean =
    !virtual &&
        name == media.name &&
        sizeBytes == media.sizeBytes &&
        modifiedMs == media.modifiedMs &&
        contentHash() == media.edgeHash
