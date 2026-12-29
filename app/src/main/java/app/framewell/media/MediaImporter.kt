package app.framewell.media

import android.content.Context
import android.content.Intent
import android.net.Uri
import app.framewell.FramewellApp
import app.framewell.diagnostics.LogLevel
import app.framewell.media.source.EdgeHasher
import app.framewell.media.source.SourceInfo
import app.framewell.media.source.VideoTrackFacts
import app.framewell.media.source.isOnRemovableVolume
import app.framewell.media.source.mediaFingerprint
import app.framewell.media.source.probeMedia
import app.framewell.media.source.readSourceInfo
import app.framewell.model.Media
import app.framewell.model.MediaKind
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File

class MediaImporter(private val context: Context) {
    private val copier = ProjectMediaCopier(context)

    suspend fun import(uri: Uri, projectDir: File): Media = withContext(Dispatchers.IO) {
        try {
            buildMedia(uri, projectDir)
        } catch (error: ImportException) {
            throw error
        } catch (error: Exception) {
            throw ImportException(DAMAGED, error)
        }
    }

    private fun buildMedia(uri: Uri, projectDir: File): Media {
        val source = readSourceInfo(context, uri)
        if (source.virtual) throw ImportException(VIRTUAL)
        if (source.sizeBytes < 0L) throw ImportException(NO_SIZE)
        keepAccess(uri)
        val probed = probeMedia(context, uri)
        logVideoTrack(probed.videoFacts)
        val stored = storedUri(uri, source, probed.kind, projectDir)
        val edgeHash = EdgeHasher.hash(context, stored, source.sizeBytes)
        return Media(
            uri = stored.toString(),
            name = source.name,
            kind = probed.kind,
            durationUs = probed.durationUs,
            sizeBytes = source.sizeBytes,
            modifiedMs = source.modifiedMs,
            edgeHash = edgeHash,
            width = probed.width,
            height = probed.height,
            frameRate = probed.frameRate,
            hasAudio = probed.hasAudio,
            videoTracks = probed.videoTracks,
            selectedVideoTrackIndex = probed.selectedVideoTrackIndex,
            colour = probed.videoFacts?.colour(),
            colourEvidence = probed.colourEvidence,
            stillEvidence = probed.stillEvidence,
            probedFingerprint = mediaFingerprint(edgeHash, source.modifiedMs),
        )
    }

    private fun storedUri(uri: Uri, source: SourceInfo, kind: MediaKind, projectDir: File): Uri =
        if (kind != MediaKind.video && uri.isOnRemovableVolume(context)) {
            copier.copy(uri, source.name, source.sizeBytes, projectDir)
        } else {
            uri
        }

    private fun logVideoTrack(facts: VideoTrackFacts?) {
        if (facts == null) return
        val diagnostics = (context.applicationContext as FramewellApp).diagnostics
        runCatching { facts.describe() }
            .onSuccess { diagnostics.record(LogLevel.INFO, SUBSYSTEM, it) }
            .onFailure { diagnostics.record(LogLevel.WARN, SUBSYSTEM, "Video track description failed: $it") }
    }

    private fun keepAccess(uri: Uri) {
        try {
            context.contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        } catch (error: SecurityException) {
            throw ImportException(NO_PERSISTABLE_ACCESS, error)
        }
    }

    private companion object {
        const val SUBSYSTEM = "media"
        const val VIRTUAL =
            "This file exists only in the cloud and has no copy on this device. Download it, then import it again."
        const val NO_SIZE =
            "This file doesn't report its size, so Framewell can't track it. Import a copy from device storage."
        const val NO_PERSISTABLE_ACCESS =
            "Framewell can't keep access to this file after a restart. Import it with the file picker instead."
        const val DAMAGED = "This file is damaged or in a format Framewell can't read."
    }
}
