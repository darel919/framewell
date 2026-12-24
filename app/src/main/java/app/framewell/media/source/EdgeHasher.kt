package app.framewell.media.source

import android.content.Context
import android.net.Uri
import app.framewell.media.ImportException
import java.io.FileInputStream
import java.io.IOException
import java.nio.ByteBuffer
import java.nio.channels.FileChannel
import java.security.MessageDigest
import kotlin.math.max
import kotlin.math.min

internal object EdgeHasher {
    private const val REGION_BYTES = 1L shl 20
    private const val CHUNK_BYTES = 64 * 1024
    private const val FAILED = "Framewell can't read enough of this file to identify it. Check that its drive is connected."

    fun hash(context: Context, uri: Uri, sizeBytes: Long): String = try {
        val descriptor = checkNotNull(context.contentResolver.openFileDescriptor(uri, "r"))
        descriptor.use { digestOf(FileInputStream(it.fileDescriptor).channel, sizeBytes) }
    } catch (error: Exception) {
        throw ImportException(FAILED, error)
    }

    private fun digestOf(channel: FileChannel, sizeBytes: Long): String {
        val digest = MessageDigest.getInstance("SHA-256")
        val headEnd = min(sizeBytes, REGION_BYTES)
        val tailStart = max(headEnd, sizeBytes - REGION_BYTES)
        digestRange(channel, digest, 0L, headEnd)
        digestRange(channel, digest, tailStart, sizeBytes)
        digest.update(ByteBuffer.allocate(Long.SIZE_BYTES).putLong(sizeBytes).array())
        return digest.digest().joinToString("") { "%02x".format(it) }
    }

    private fun digestRange(channel: FileChannel, digest: MessageDigest, start: Long, end: Long) {
        val buffer = ByteBuffer.allocate(CHUNK_BYTES)
        var position = start
        while (position < end) {
            buffer.clear()
            buffer.limit(min(CHUNK_BYTES.toLong(), end - position).toInt())
            val read = channel.read(buffer, position)
            if (read <= 0) throw IOException("File ended before its reported size")
            digest.update(buffer.array(), 0, read)
            position += read
        }
    }
}
