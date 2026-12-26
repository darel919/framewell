package app.framewell.ml.speech

import java.io.File
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL

internal object SpeechModelDownload {
    private const val BUFFER_BYTES = 64 * 1024
    private const val TIMEOUT_MS = 30_000

    fun ensureReady(directory: File, onBytes: (done: Long, total: Long) -> Unit): File {
        directory.mkdirs()
        val status = SpeechCore.modelStatus(directory.path)
        status.files.filterNot { it.ready }.forEach { fetch(directory, it, onBytes) }
        return File(directory, status.model)
    }

    private fun fetch(directory: File, file: SpeechFile, onBytes: (Long, Long) -> Unit) {
        val part = File(directory, "${file.name}.part")
        try {
            download(file.url, part, file.bytes, onBytes)
            SpeechCore.verifyFile(file.name, part.path)
            val target = File(directory, file.name)
            check(part.renameTo(target)) { "The downloaded ${file.name} could not be saved" }
        } finally {
            part.delete()
        }
    }

    private fun download(url: String, target: File, expectedBytes: Long, onBytes: (Long, Long) -> Unit) {
        val connection = URL(url).openConnection() as HttpURLConnection
        try {
            connection.connectTimeout = TIMEOUT_MS
            connection.readTimeout = TIMEOUT_MS
            check(connection.responseCode == HttpURLConnection.HTTP_OK) {
                "The speech model server answered ${connection.responseCode}"
            }
            copy(connection.inputStream, target, expectedBytes, onBytes)
        } finally {
            connection.disconnect()
        }
    }

    private fun copy(input: InputStream, target: File, total: Long, onBytes: (Long, Long) -> Unit) {
        input.use { source ->
            target.outputStream().use { output ->
                val buffer = ByteArray(BUFFER_BYTES)
                var done = 0L
                while (true) {
                    val read = source.read(buffer)
                    if (read < 0) break
                    output.write(buffer, 0, read)
                    done += read
                    onBytes(done, total)
                }
            }
        }
    }
}
