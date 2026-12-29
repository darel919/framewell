package app.framewell.export

import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.provider.MediaStore
import android.util.Log
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import java.io.File
import java.io.IOException
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.put

private const val TAG = "GalleryPublisher"
private const val FOLDER = "Movies/Framewell/"
private const val MIME_TYPE_MP4 = "video/mp4"
private const val PENDING = 1
private const val AUDIO_FOLDER = "Music/Framewell/"
private const val MIME_TYPE_M4A = "audio/mp4"
private enum class RowState { Missing, Pending, Published }

internal fun galleryFileName(projectName: String): String = askCore("export", "galleryFileName") {
    put("projectName", projectName)
}.let(CoreJson::string)

internal class GalleryPublisher(private val context: Context) {
    private val resolver = context.contentResolver
    private fun collection(audioOnly: Boolean): Uri = if (audioOnly) {
        MediaStore.Audio.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY)
    } else {
        MediaStore.Video.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY)
    }

    suspend fun publish(
        staged: File,
        displayName: String,
        previous: Uri?,
        audioOnly: Boolean,
        recordRow: (Uri) -> Unit,
    ): Uri {
        val row = previous?.takeIf { rowState(it) != RowState.Missing } ?: createPending(displayName, audioOnly)
        val copier = DestinationCopier(context)
        if (rowState(row) == RowState.Published) {
            verifyPublished(copier, staged, row)
            return row
        }
        try {
            return copier.publishPending(staged, row, record = recordRow)
        } catch (failure: Throwable) {
            runCatching { discardPending(row) }.onFailure { failure.addSuppressed(it) }
            throw failure
        }
    }

    private suspend fun verifyPublished(copier: DestinationCopier, staged: File, row: Uri) {
        try {
            copier.verify(staged, row)
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            runCatching { removeRow(row) }.onFailure { failure.addSuppressed(it) }
            throw failure
        }
    }

    fun discardPending(row: Uri?) {
        if (row == null || rowState(row) != RowState.Pending) return
        removeRow(row)
    }

    private fun removeRow(row: Uri) {
        check(resolver.delete(row, null, null) == 1) { "The gallery entry could not be removed." }
    }

    fun sweepAbandoned(keep: Uri?) {
        (ownPendingRows(false) + ownPendingRows(true)).filter { row -> row != keep }.forEach { row ->
            runCatching { resolver.delete(row, null, null) }
                .onFailure { Log.w(TAG, "Could not remove an abandoned gallery entry", it) }
        }
    }

    private fun createPending(displayName: String, audioOnly: Boolean): Uri {
        val values = ContentValues().apply {
            put(MediaStore.MediaColumns.DISPLAY_NAME, displayName)
            put(MediaStore.MediaColumns.MIME_TYPE, if (audioOnly) MIME_TYPE_M4A else MIME_TYPE_MP4)
            put(MediaStore.MediaColumns.RELATIVE_PATH, if (audioOnly) AUDIO_FOLDER else FOLDER)
            put(MediaStore.MediaColumns.IS_PENDING, PENDING)
        }
        return resolver.insert(collection(audioOnly), values) ?: throw IOException("The gallery did not create a media entry.")
    }

    private fun rowState(row: Uri): RowState {
        val cursor = resolver.query(row, arrayOf(MediaStore.MediaColumns.IS_PENDING), null, null, null)
            ?: return RowState.Missing
        return cursor.use { rows ->
            when {
                !rows.moveToFirst() -> RowState.Missing
                rows.getInt(0) == PENDING -> RowState.Pending
                else -> RowState.Published
            }
        }
    }

    private fun ownPendingRows(audioOnly: Boolean): List<Uri> {
        val collection = collection(audioOnly)
        val selection = "${MediaStore.MediaColumns.IS_PENDING} = ? AND " +
            "${MediaStore.MediaColumns.OWNER_PACKAGE_NAME} = ? AND ${MediaStore.MediaColumns.RELATIVE_PATH} = ?"
        val arguments = arrayOf(PENDING.toString(), context.packageName, if (audioOnly) AUDIO_FOLDER else FOLDER)
        val cursor = resolver.query(collection, arrayOf(MediaStore.MediaColumns._ID), selection, arguments, null)
            ?: return emptyList()
        return cursor.use { rows ->
            buildList { while (rows.moveToNext()) add(ContentUris.withAppendedId(collection, rows.getLong(0))) }
        }
    }
}
