package app.framewell.export

import android.content.ContentResolver
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive

internal class DestinationCopier(private val resolver: ContentResolver) {
    suspend fun copy(source: File, destination: Uri) {
        val sink = open(destination)
        try {
            sink.use { output -> writeTo(source, output) }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Throwable) {
            runCatching { discard(destination) }.onFailure { failure.addSuppressed(it) }
            throw failure
        }
    }

    suspend fun write(source: File, destination: Uri) {
        open(destination).use { output -> writeTo(source, output) }
    }

    fun discard(destination: Uri) {
        if (!DocumentsContract.deleteDocument(resolver, destination)) truncate(destination)
    }

    fun truncate(destination: Uri) {
        open(destination).close()
    }

    private fun open(destination: Uri): ParcelFileDescriptor.AutoCloseOutputStream {
        val descriptor = resolver.openFileDescriptor(destination, "wt") ?: throw IOException(NOT_WRITABLE)
        return ParcelFileDescriptor.AutoCloseOutputStream(descriptor)
    }

    private suspend fun writeTo(source: File, output: ParcelFileDescriptor.AutoCloseOutputStream) {
        source.inputStream().use { input -> copyChunks(input, output) }
        output.fd.sync()
    }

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
