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
    val plannedName: String?,
    val recordName: (String) -> Unit,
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
        val name = request.plannedName ?: names.name.also(request.recordName)
        if (request.plannedName != null) {
            children[name]?.let { existing ->
                copier.resumePublished(request.staged, existing)?.let { return it.also(request.record) }
                throw OutputRejected("The planned export name is already in use. Choose another destination.")
            }
        }
        children[names.temp]?.let { remove(it) }
        val temp = treeUriOf(createDocument(request.mimeType, names.temp))
        return if (stageOf(temp) == "rename") {
            renameInto(request, temp, name)
        } else {
            remove(temp)
            throw OutputRejected("This folder cannot safely publish an export because it does not support renaming. Choose another folder or Gallery.")
        }
    }

    private suspend fun recover(staged: File, prior: Uri): Uri? {
        if (!exists(prior)) return null
        copier.resumePublished(staged, prior)?.let { return it }
        throw OutputRejected("The previous folder export could not be verified. Inspect or remove it before retrying.")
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

    private fun createDocument(mimeType: String, name: String): Uri =
        DocumentsContract.createDocument(resolver, parent, mimeType, name)
            ?: throw IOException("The folder did not create $name.")

    private fun children(): Map<String, Uri> {
        val listing = DocumentsContract.buildChildDocumentsUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree))
        val columns = arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID, DocumentsContract.Document.COLUMN_DISPLAY_NAME)
        val rows = resolver.query(listing, columns, null, null, null) ?: throw IOException("The folder could not be listed.")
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
        resolver.openFileDescriptor(document, "r")?.use { true } ?: false
    } catch (missing: IOException) {
        false
    }

    private fun remove(document: Uri) {
        if (!DocumentsContract.deleteDocument(resolver, document)) throw IOException("The folder could not remove the unfinished export.")
    }

    private fun treeDocument(documentId: String): Uri = DocumentsContract.buildDocumentUriUsingTree(tree, documentId)

    private fun treeUriOf(document: Uri): Uri = treeDocument(DocumentsContract.getDocumentId(document))
}
