package app.framewell.device.benchmark

import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream

internal class StorageReadProbe(private val cacheDir: File) {
    fun measure(): Float {
        val directory = File(cacheDir, DIRECTORY_NAME)
        val file = File(directory, FILE_NAME)
        try {
            directory.mkdirs()
            write(file)
            return FileInputStream(file).readMbPerSec(PROBE_BYTES)
        } finally {
            directory.deleteRecursively()
        }
    }

    private fun write(file: File) {
        val chunk = ByteArray(CHUNK_BYTES)
        FileOutputStream(file).use { output ->
            repeat((PROBE_BYTES / CHUNK_BYTES).toInt()) { output.write(chunk) }
            output.fd.sync()
        }
    }

    private companion object {
        const val DIRECTORY_NAME = "storage-probe"
        const val FILE_NAME = "probe.bin"
        const val PROBE_BYTES = 32L * 1024 * 1024
        const val CHUNK_BYTES = 1024 * 1024
    }
}
