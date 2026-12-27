package app.framewell.export

import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.provider.MediaStore
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import java.io.DataInputStream
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.serialization.json.put

internal class DestinationCopier(private val context: Context) {
    private val resolver = context.contentResolver

    suspend fun publishPending(source: File, destination: Uri, owned: Boolean = false, record: (Uri) -> Unit): Uri {
        val staged = destination.authority == MediaStore.AUTHORITY && pendingState(destination) == 1
        return when (destinationPlan(destination, staged, owned)) {
            "pending" -> publishStaged(source, destination, record)
            "direct", "recopy" -> publishNewDocument(source, destination, record)
            else -> throw OutputRejected(context.getString(R.string.publish_existing_content))
        }
    }

    private fun destinationPlan(destination: Uri, staged: Boolean, owned: Boolean): String {
        val newDocument = destination.authority != MediaStore.AUTHORITY
        val plan = askCore("export", "destinationPlan") {
            put("pending", staged)
            put("newDocument", newDocument)
            put("existingBytes", sizeOf(destination))
            put("owned", owned)
        }
        return CoreJson.string(plan)
    }

    private suspend fun publishStaged(source: File, destination: Uri, record: (Uri) -> Unit): Uri {
        record(destination)
        write(source, destination)
        verify(source, destination)
        currentCoroutineContext().ensureActive()
        val values = ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }
        check(resolver.update(destination, values, null, null) == 1) { context.getString(R.string.publish_not_published) }
        return destination
    }

    private suspend fun publishNewDocument(source: File, destination: Uri, record: (Uri) -> Unit): Uri {
        record(destination)
        try {
            write(source, destination)
            verify(source, destination)
        } catch (failure: Throwable) {
            runCatching { discard(destination) }.onFailure { failure.addSuppressed(it) }
            throw failure
        }
        return destination
    }

    private fun discard(destination: Uri) {
        if (!DocumentsContract.deleteDocument(resolver, destination)) {
            resolver.openFileDescriptor(destination, "wt")?.close()
        }
    }

    suspend fun resumePublished(source: File, destination: Uri): Uri? {
        if (destination.authority == MediaStore.AUTHORITY && pendingState(destination) != 0) return null
        if (sizeOf(destination) == 0L) return null
        return destination.takeIf { readsBack(source, it) }
    }

    suspend fun discardUnverified(source: File, destination: Uri) {
        val existing = runCatching { sizeOf(destination) }.getOrNull()
        val verified = source.isFile && existing == source.length() && readsBack(source, destination)
        val decision = CoreJson.string(
            askCore("export", "discardUnverified") {
                put("sourcePresent", source.isFile)
                put("existingBytes", existing)
                put("sourceBytes", source.length())
                put("verified", verified)
            },
        )
        if (decision == "discard") discard(destination)
    }

    private suspend fun readsBack(source: File, destination: Uri): Boolean = try {
        verify(source, destination)
        true
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (mismatch: IllegalStateException) {
        false
    } catch (unreadable: IOException) {
        false
    }

    private fun sizeOf(destination: Uri): Long? =
        resolver.openFileDescriptor(destination, "r")?.use { it.statSize }

    private fun pendingState(destination: Uri): Int? =
        resolver.query(destination, arrayOf(MediaStore.MediaColumns.IS_PENDING), null, null, null)
            ?.use { if (it.moveToFirst()) it.getInt(0) else null }

    suspend fun write(source: File, destination: Uri) {
        val coroutine = currentCoroutineContext()
        writeSynced(source, destination) { coroutine.ensureActive() }
    }

    fun writeSynced(source: File, destination: Uri, checkActive: () -> Unit = {}) {
        val descriptor = resolver.openFileDescriptor(destination, "wt") ?: throw IOException(context.getString(R.string.publish_not_writable))
        ParcelFileDescriptor.AutoCloseOutputStream(descriptor).use { sink ->
            source.inputStream().use { input -> copyChunks(input, sink, checkActive) }
            sink.fd.sync()
        }
    }

    suspend fun verify(source: File, destination: Uri) {
        val input = resolver.openInputStream(destination) ?: throw IOException(context.getString(R.string.publish_readback_unavailable))
        DataInputStream(input).use { copy ->
            source.inputStream().use { original ->
                val expected = ByteArray(BUFFER_BYTES)
                val observed = ByteArray(BUFFER_BYTES)
                while (true) {
                    currentCoroutineContext().ensureActive()
                    val read = original.read(expected)
                    if (read == -1) break
                    copy.readFully(observed, 0, read)
                    check((0 until read).all { expected[it] == observed[it] }) { context.getString(R.string.publish_copy_mismatch) }
                }
                check(copy.read() == -1) { context.getString(R.string.publish_extra_bytes) }
            }
        }
    }

    private fun copyChunks(input: InputStream, output: OutputStream, checkActive: () -> Unit) {
        val buffer = ByteArray(BUFFER_BYTES)
        while (true) {
            checkActive()
            val read = input.read(buffer)
            if (read == -1) return
            output.write(buffer, 0, read)
        }
    }

    private companion object {
        const val BUFFER_BYTES = 256 * 1024
    }
}
