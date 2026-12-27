package app.framewell.export

import android.content.ContentResolver
import android.net.Uri
import android.provider.DocumentsContract
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import java.io.File
import java.io.IOException
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.put

internal class FolderPublish(
    val staged: File,
    val jobId: String,
    val displayName: String,
    val mimeType: String,
    val prior: Uri?,
    val onInPlace: () -> Unit,
    val record: (Uri) -> Unit,
)

@Serializable
private data class FolderNames(val name: String, val temp: String)

internal class FolderPublisher(private val resolver: ContentResolver, private val tree: Uri) {
    private val copier = DestinationCopier(resolver)
    private val parent = treeDocument(DocumentsContract.getTreeDocumentId(tree))

    suspend fun publish(request: FolderPublish): Uri {
        request.prior?.let { recover(request.staged, it) }?.let { return it }
        val children = children()
        val names = folderNames(request.displayName, children.keys.toList(), request.jobId)
        children[names.temp]?.let { remove(it) }
        val temp = treeUriOf(createDocument(request.mimeType, names.temp))
        return if (stageOf(temp) == "rename") {
            renameInto(request, temp, names.name)
        } else {
            remove(temp)
            request.onInPlace()
            writeNew(request, names.name)
        }
    }

    private suspend fun recover(staged: File, prior: Uri): Uri? {
        if (!exists(prior)) return null
        copier.resumePublished(staged, prior)?.let { return it }
        copier.writeSynced(staged, prior)
        copier.verify(staged, prior)
        return prior
    }

    private suspend fun renameInto(request: FolderPublish, temp: Uri, name: String): Uri {
        try {
            copier.write(request.staged, temp)
            copier.verify(request.staged, temp)
        } catch (failure: Throwable) {
            runCatching { remove(temp) }.onFailure { failure.addSuppressed(it) }
            throw failure
        }
        val renamed = DocumentsContract.renameDocument(resolver, temp, name)
            ?: throw IOException("The folder did not rename the verified copy.")
        return treeUriOf(renamed).also(request.record)
    }

    private suspend fun writeNew(request: FolderPublish, name: String): Uri {
        val target = treeUriOf(createDocument(request.mimeType, name))
        request.record(target)
        try {
            copier.write(request.staged, target)
            copier.verify(request.staged, target)
        } catch (failure: Throwable) {
            runCatching { remove(target) }.onFailure { failure.addSuppressed(it) }
            throw failure
        }
        return target
    }

    private fun createDocument(mimeType: String, name: String): Uri =
        DocumentsContract.createDocument(resolver, parent, mimeType, name)
            ?: throw IOException("The folder did not create $name.")

    private fun children(): Map<String, Uri> {
        val listing = DocumentsContract.buildChildDocumentsUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree))
        val columns = arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID, DocumentsContract.Document.COLUMN_DISPLAY_NAME)
        val rows = resolver.query(listing, columns, null, null, null) ?: return emptyMap()
        return rows.use { cursor ->
            buildMap<String, Uri> {
                while (cursor.moveToNext()) put(cursor.getString(1).orEmpty(), treeDocument(cursor.getString(0)))
            }
        }
    }

    private fun folderNames(displayName: String, taken: List<String>, jobId: String): FolderNames {
        val element = askCore("export", "folderNames") {
            put("displayName", displayName)
            put("taken", JsonArray(taken.map { JsonPrimitive(it) }))
            put("jobId", jobId)
        }
        return CoreJson.format.decodeFromJsonElement(FolderNames.serializer(), element)
    }

    private fun stageOf(temp: Uri): String {
        val renamable = (flagsOf(temp) and DocumentsContract.Document.FLAG_SUPPORTS_RENAME) != 0
        return CoreJson.string(askCore("export", "folderStage") { put("renamable", renamable) })
    }

    private fun flagsOf(document: Uri): Int {
        val rows = resolver.query(document, arrayOf(DocumentsContract.Document.COLUMN_FLAGS), null, null, null) ?: return 0
        return rows.use { cursor -> if (cursor.moveToFirst()) cursor.getInt(0) else 0 }
    }

    private fun exists(document: Uri): Boolean = try {
        resolver.openFileDescriptor(document, "r")?.close()
        true
    } catch (missing: IOException) {
        false
    }

    private fun remove(document: Uri) {
        DocumentsContract.deleteDocument(resolver, document)
    }

    private fun treeDocument(documentId: String): Uri = DocumentsContract.buildDocumentUriUsingTree(tree, documentId)

    private fun treeUriOf(document: Uri): Uri = treeDocument(DocumentsContract.getDocumentId(document))
}
