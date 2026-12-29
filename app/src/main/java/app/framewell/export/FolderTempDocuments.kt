package app.framewell.export

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import java.io.FileNotFoundException
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.put

@Serializable
internal data class FolderTempDocument(
    val jobId: String,
    val uri: String,
    val tempName: String,
    val expectedBytes: Long = 0L,
)

private data class FolderTempState(val displayName: String?, val sizeBytes: Long?)

internal class FolderTempDocuments(context: Context) {
    private val resolver = context.contentResolver
    private val preferences = context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)

    fun record(document: FolderTempDocument) {
        synchronized(LOCK) {
            val documents = read().filterNot { it.uri == document.uri } + document
            check(write(documents))
        }
    }

    fun forget(uri: Uri) {
        synchronized(LOCK) { write(read().filterNot { it.uri == uri.toString() }) }
    }

    fun removeForJob(jobId: String) {
        synchronized(LOCK) { removeWhere { it.jobId == jobId } }
    }

    fun removeAbandoned() {
        synchronized(LOCK) { removeWhere { true } }
    }

    private fun removeWhere(selected: (FolderTempDocument) -> Boolean) {
        val documents = read()
        val remaining = documents.toMutableList()
        documents.filter(selected).forEach { document ->
            val uri = Uri.parse(document.uri)
            val state = runCatching { tempState(uri) }.getOrNull()
            when (runCatching {
                tempDeleteDecision(state?.displayName, state?.sizeBytes, document.tempName, document.expectedBytes)
            }.getOrNull()) {
                "delete" -> if (delete(uri)) remaining.remove(document)
                "preserve" -> remaining.remove(document)
                else -> Unit
            }
        }
        write(remaining)
    }

    private fun tempState(uri: Uri): FolderTempState? = try {
        val rows = resolver.query(
            uri,
            arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME, DocumentsContract.Document.COLUMN_SIZE),
            null,
            null,
            null,
        ) ?: return null
        rows.use { cursor ->
            if (!cursor.moveToFirst()) return@use null
            val size = if (cursor.isNull(1)) null else cursor.getLong(1).takeIf { it >= 0L }
            FolderTempState(cursor.getString(0), size)
        }
    } catch (missing: FileNotFoundException) {
        FolderTempState("", null)
    } catch (failure: Exception) {
        null
    }

    private fun delete(uri: Uri): Boolean = try {
        DocumentsContract.deleteDocument(resolver, uri)
    } catch (failure: Exception) {
        false
    }

    private fun read(): List<FolderTempDocument> = runCatching {
        val encoded = preferences.getString(KEY, null) ?: return emptyList()
        CoreJson.format.decodeFromString(ListSerializer(FolderTempDocument.serializer()), encoded)
    }.getOrDefault(emptyList())

    private fun write(documents: List<FolderTempDocument>): Boolean =
        preferences.edit()
            .putString(KEY, CoreJson.format.encodeToString(ListSerializer(FolderTempDocument.serializer()), documents))
            .commit()

    companion object {
        private val LOCK = Any()
        private const val PREFERENCES = "folder_temp_documents"
        private const val KEY = "documents"
    }
}

private fun tempDeleteDecision(
    currentName: String?,
    currentSize: Long?,
    tempName: String,
    expectedSize: Long,
): String = CoreJson.string(
    askCore("export", "folderTempDecision") {
        put("currentName", currentName)
        put("currentSize", currentSize)
        put("tempName", tempName)
        put("expectedSize", expectedSize)
    },
)
