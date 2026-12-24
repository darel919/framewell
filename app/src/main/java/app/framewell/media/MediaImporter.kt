package app.framewell.media

import android.content.Context
import android.content.Intent
import android.net.Uri
import app.framewell.media.source.EdgeHasher
import app.framewell.media.source.probeMedia
import app.framewell.media.source.readSourceInfo
import app.framewell.model.Media
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class MediaImporter(private val context: Context) {
    suspend fun import(uri: Uri): Media = withContext(Dispatchers.IO) {
        try {
            buildMedia(uri)
        } catch (error: ImportException) {
            throw error
        } catch (error: Exception) {
            throw ImportException(DAMAGED, error)
        }
    }

    private fun buildMedia(uri: Uri): Media {
        val source = readSourceInfo(context, uri)
        if (source.virtual) throw ImportException(VIRTUAL)
        if (source.sizeBytes < 0L) throw ImportException(NO_SIZE)
        keepAccess(uri)
        val probed = probeMedia(context, uri)
        return Media(
            uri = uri.toString(),
            name = source.name,
            kind = probed.kind,
            durationUs = probed.durationUs,
            sizeBytes = source.sizeBytes,
            modifiedMs = source.modifiedMs,
            edgeHash = EdgeHasher.hash(context, uri, source.sizeBytes),
            width = probed.width,
            height = probed.height,
            hasAudio = probed.hasAudio,
        )
    }

    private fun keepAccess(uri: Uri) {
        try {
            context.contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        } catch (error: SecurityException) {
            throw ImportException(NO_PERSISTABLE_ACCESS, error)
        }
    }

    private companion object {
        const val VIRTUAL =
            "This file exists only in the cloud and has no copy on this device. Download it, then import it again."
        const val NO_SIZE =
            "This file doesn't report its size, so Framewell can't track it. Import a copy from device storage."
        const val NO_PERSISTABLE_ACCESS =
            "Framewell can't keep access to this file after a restart. Import it with the file picker instead."
        const val DAMAGED = "This file is damaged or in a format Framewell can't read."
    }
}
