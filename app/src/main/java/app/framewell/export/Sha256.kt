package app.framewell.export

import java.io.File
import java.security.MessageDigest

private const val ALGORITHM = "SHA-256"
private const val BUFFER_BYTES = 256 * 1024

internal fun sha256Of(bytes: ByteArray): String = MessageDigest.getInstance(ALGORITHM).digest(bytes).toHex()

internal fun sha256Of(file: File): String {
    val digest = MessageDigest.getInstance(ALGORITHM)
    file.inputStream().use { input ->
        val buffer = ByteArray(BUFFER_BYTES)
        while (true) {
            val read = input.read(buffer)
            if (read < 0) break
            digest.update(buffer, 0, read)
        }
    }
    return digest.digest().toHex()
}

private fun ByteArray.toHex(): String = joinToString("") { byte -> "%02x".format(byte) }
