package app.framewell.media

import android.content.Context
import android.net.Uri
import app.framewell.media.source.EdgeHasher
import app.framewell.media.source.isSameSource
import app.framewell.media.source.needsContentHash
import app.framewell.media.source.readSourceInfo
import app.framewell.model.Media
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class Relinker(private val context: Context) {
    suspend fun matches(media: Media, uri: Uri): Boolean = withContext(Dispatchers.IO) {
        try {
            val candidate = readSourceInfo(context, uri)
            val contentHash = if (needsContentHash(media, candidate)) {
                EdgeHasher.hash(context, uri, candidate.sizeBytes)
            } else {
                null
            }
            isSameSource(media, candidate, contentHash)
        } catch (error: ImportException) {
            false
        }
    }
}
