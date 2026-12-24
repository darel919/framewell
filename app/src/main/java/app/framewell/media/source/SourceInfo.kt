package app.framewell.media.source

import android.content.Context
import android.database.Cursor
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import app.framewell.media.ImportException

internal data class SourceInfo(
    val name: String,
    val sizeBytes: Long,
    val modifiedMs: Long,
    val virtual: Boolean,
)

private const val UNREADABLE =
    "Framewell can't read this file. Check that its drive is connected and the file is still shared with Framewell."
private const val UNKNOWN_SIZE = -1L

private val PROJECTION = arrayOf(
    OpenableColumns.DISPLAY_NAME,
    OpenableColumns.SIZE,
    DocumentsContract.Document.COLUMN_LAST_MODIFIED,
    DocumentsContract.Document.COLUMN_FLAGS,
)

internal fun readSourceInfo(context: Context, uri: Uri): SourceInfo = try {
    context.contentResolver.query(uri, PROJECTION, null, null, null)?.use { cursor ->
        if (cursor.moveToFirst()) cursor.toSourceInfo(context, uri) else throw ImportException(UNREADABLE)
    } ?: throw ImportException(UNREADABLE)
} catch (error: ImportException) {
    throw error
} catch (error: Exception) {
    throw ImportException(UNREADABLE, error)
}

private fun Cursor.toSourceInfo(context: Context, uri: Uri): SourceInfo {
    val flags = long(DocumentsContract.Document.COLUMN_FLAGS) ?: 0L
    return SourceInfo(
        name = string(OpenableColumns.DISPLAY_NAME) ?: uri.lastPathSegment.orEmpty(),
        sizeBytes = long(OpenableColumns.SIZE) ?: descriptorLength(context, uri),
        modifiedMs = long(DocumentsContract.Document.COLUMN_LAST_MODIFIED) ?: 0L,
        virtual = (flags and DocumentsContract.Document.FLAG_VIRTUAL_DOCUMENT.toLong()) != 0L,
    )
}

private fun Cursor.string(column: String): String? {
    val index = getColumnIndex(column)
    return if (index >= 0 && !isNull(index)) getString(index) else null
}

private fun Cursor.long(column: String): Long? {
    val index = getColumnIndex(column)
    return if (index >= 0 && !isNull(index)) getLong(index) else null
}

private fun descriptorLength(context: Context, uri: Uri): Long =
    context.contentResolver.openAssetFileDescriptor(uri, "r")?.use { it.length } ?: UNKNOWN_SIZE
