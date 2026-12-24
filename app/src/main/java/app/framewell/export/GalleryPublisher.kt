package app.framewell.export

import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.provider.MediaStore
import android.util.Log
import java.io.File
import java.io.IOException

private const val TAG = "GalleryPublisher"
private const val FOLDER = "Movies/Framewell/"
private const val MIME_TYPE_MP4 = "video/mp4"
private const val PENDING = 1
private const val PUBLISHED = 0
private const val MAX_NAME_CHARS = 200
private const val DEFAULT_NAME = "Framewell export"
private val INVALID_FILE_NAME_CHARS = Regex("""[\\/:*?"<>|]""")

private enum class RowState { Missing, Pending, Published }

internal fun galleryFileName(projectName: String): String {
    val safe = projectName.replace(INVALID_FILE_NAME_CHARS, "_").trim().take(MAX_NAME_CHARS).ifBlank { DEFAULT_NAME }
    return "$safe.mp4"
}

internal class GalleryPublisher(private val context: Context) {
    private val resolver = context.contentResolver
    private val collection: Uri = MediaStore.Video.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY)

    suspend fun publish(
        staged: File,
        displayName: String,
        previous: Uri?,
        expectation: OutputExpectation,
        recordRow: (Uri) -> Unit,
    ): Uri {
        val row = previous?.takeIf { rowState(it) != RowState.Missing } ?: createPending(displayName, recordRow)
        if (rowState(row) == RowState.Published) return row
        try {
            DestinationCopier(resolver).write(staged, row)
            verifyPublished(row, staged, expectation)
            clearPending(row)
        } catch (failure: Throwable) {
            runCatching { discardPending(row) }.onFailure { failure.addSuppressed(it) }
            throw failure
        }
        return row
    }

    fun discardPending(row: Uri?) {
        if (row == null || rowState(row) != RowState.Pending) return
        check(resolver.delete(row, null, null) == 1) { "The gallery entry could not be removed." }
    }

    fun sweepAbandoned(keep: Uri?) {
        ownPendingRows().filter { row -> row != keep }.forEach { row ->
            runCatching { resolver.delete(row, null, null) }
                .onFailure { Log.w(TAG, "Could not remove an abandoned gallery entry", it) }
        }
    }

    private fun createPending(displayName: String, recordRow: (Uri) -> Unit): Uri {
        val values = ContentValues().apply {
            put(MediaStore.MediaColumns.DISPLAY_NAME, displayName)
            put(MediaStore.MediaColumns.MIME_TYPE, MIME_TYPE_MP4)
            put(MediaStore.MediaColumns.RELATIVE_PATH, FOLDER)
            put(MediaStore.MediaColumns.IS_PENDING, PENDING)
        }
        val row = resolver.insert(collection, values) ?: throw IOException("The gallery did not create a video entry.")
        recordRow(row)
        return row
    }

    private fun verifyPublished(row: Uri, staged: File, expectation: OutputExpectation) {
        val descriptor = resolver.openFileDescriptor(row, "r") ?: throw IOException("The gallery entry cannot be opened.")
        descriptor.use { pfd ->
            check(pfd.statSize == staged.length()) {
                "The gallery copy is ${pfd.statSize} bytes, expected ${staged.length()}."
            }
            val timeline = OutputProbe.ofDescriptor(pfd.fileDescriptor)
            check(OutputIntegrity.firstIssue(expectation, timeline) == null) { "The gallery copy failed the export check." }
        }
    }

    private fun clearPending(row: Uri) {
        val values = ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, PUBLISHED) }
        val updated = resolver.update(row, values, null, null)
        check(updated == 1 && rowState(row) == RowState.Published) { "The gallery did not finish publishing the video." }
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

    private fun ownPendingRows(): List<Uri> {
        val selection = "${MediaStore.MediaColumns.IS_PENDING} = ? AND " +
            "${MediaStore.MediaColumns.OWNER_PACKAGE_NAME} = ? AND ${MediaStore.MediaColumns.RELATIVE_PATH} = ?"
        val arguments = arrayOf(PENDING.toString(), context.packageName, FOLDER)
        val cursor = resolver.query(collection, arrayOf(MediaStore.MediaColumns._ID), selection, arguments, null)
            ?: return emptyList()
        return cursor.use { rows ->
            buildList { while (rows.moveToNext()) add(ContentUris.withAppendedId(collection, rows.getLong(0))) }
        }
    }
}
