package app.framewell.export

import android.content.ContentResolver
import android.net.Uri
import android.provider.DocumentsContract
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive

internal class DestinationCopier(private val resolver: ContentResolver) {
    suspend fun copy(source: File, destination: Uri) {
        val sink = open(destination)
        try {
            sink.use { output ->
                source.inputStream().use { input -> copyChunks(input, output) }
            }
        } catch (failure: Throwable) {
            runCatching { discard(destination) }.onFailure { failure.addSuppressed(it) }
            throw failure
        }
    }

    fun discard(destination: Uri) {
        if (!DocumentsContract.deleteDocument(resolver, destination)) truncate(destination)
    }

    fun truncate(destination: Uri) {
        open(destination).close()
    }

    private fun open(destination: Uri): OutputStream =
        resolver.openOutputStream(destination, "wt") ?: throw IOException(NOT_WRITABLE)

    private suspend fun copyChunks(input: InputStream, output: OutputStream) {
        val buffer = ByteArray(BUFFER_BYTES)
        while (true) {
            currentCoroutineContext().ensureActive()
            val read = input.read(buffer)
            if (read == -1) return
            output.write(buffer, 0, read)
        }
    }

    private companion object {
        const val BUFFER_BYTES = 256 * 1024
        const val NOT_WRITABLE = "Destination is not writable."
    }
}
