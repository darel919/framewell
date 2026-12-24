package app.framewell.export

import android.content.ContentResolver
import android.net.Uri
import android.provider.DocumentsContract
import java.io.File
import java.io.IOException

internal class DestinationCopier(private val resolver: ContentResolver) {
    fun copy(source: File, destination: Uri) {
        val sink = resolver.openOutputStream(destination, "wt") ?: throw IOException("Destination is not writable.")
        try {
            sink.use { output ->
                source.inputStream().use { input -> input.copyTo(output, BUFFER_BYTES) }
            }
        } catch (failure: Throwable) {
            removePartial(destination, failure)
            throw failure
        }
    }

    fun discardEmpty(destination: Uri) {
        val empty = resolver.openFileDescriptor(destination, "r")?.use { it.statSize == 0L } ?: false
        if (empty) DocumentsContract.deleteDocument(resolver, destination)
    }

    private fun removePartial(destination: Uri, failure: Throwable) {
        try {
            if (!DocumentsContract.deleteDocument(resolver, destination)) {
                failure.addSuppressed(IOException("Partial file at the destination could not be removed."))
            }
        } catch (cleanup: Exception) {
            failure.addSuppressed(cleanup)
        }
    }

    private companion object {
        const val BUFFER_BYTES = 256 * 1024
    }
}
