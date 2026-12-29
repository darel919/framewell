package app.framewell.portable

import java.io.InputStream
import java.io.OutputStream
import java.security.MessageDigest

internal const val COPY_BUFFER_BYTES = 64 * 1024

internal class CopiedEntry(val sizeBytes: Long, val sha256: String)

internal fun copyEntry(input: InputStream, output: OutputStream, admit: (Long) -> Unit): CopiedEntry {
    val digest = MessageDigest.getInstance("SHA-256")
    val buffer = ByteArray(COPY_BUFFER_BYTES)
    var copied = 0L
    while (true) {
        val read = input.read(buffer)
        if (read < 0) return CopiedEntry(copied, digest.digest().toHex())
        copied += read
        admit(copied)
        output.write(buffer, 0, read)
        digest.update(buffer, 0, read)
    }
}

private fun ByteArray.toHex(): String = joinToString("") { "%02x".format(it) }
