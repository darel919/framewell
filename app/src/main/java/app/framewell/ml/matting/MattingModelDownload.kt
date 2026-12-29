package app.framewell.ml.matting

import java.io.File
import java.net.HttpURLConnection
import java.net.URI

private const val TIMEOUT_MS = 30_000

internal suspend fun prepareMattingModel(
    directory: File,
    checkpoint: suspend () -> Unit,
    onBytes: suspend (Long, Long) -> Unit,
): File {
    val model = mattingModel(directory)
    val target = File(directory, model.name)
    if (model.ready) return target
    directory.mkdirs()
    val partial = File.createTempFile("matting-", ".part", directory)
    try {
        fetch(model, partial, checkpoint, onBytes)
        verifyMattingModel(partial)
        check(partial.renameTo(target)) { "The verified model could not be saved" }
        return target
    } finally {
        partial.delete()
    }
}

private suspend fun fetch(
    model: MattingModel,
    target: File,
    checkpoint: suspend () -> Unit,
    onBytes: suspend (Long, Long) -> Unit,
) {
    val connection = URI(model.url).toURL().openConnection() as HttpURLConnection
    try {
        connection.connectTimeout = TIMEOUT_MS
        connection.readTimeout = TIMEOUT_MS
        connection.instanceFollowRedirects = false
        check(connection.responseCode == HttpURLConnection.HTTP_OK) {
            "The model server returned HTTP ${connection.responseCode}"
        }
        connection.inputStream.use { input ->
            target.outputStream().use { output ->
                val buffer = ByteArray(DEFAULT_BUFFER_SIZE)
                var copied = 0L
                while (true) {
                    checkpoint()
                    val read = input.read(buffer)
                    if (read < 0) break
                    copied += read
                    check(copied <= model.bytes) { "The model response exceeds the verified size" }
                    output.write(buffer, 0, read)
                    onBytes(copied, model.bytes)
                }
            }
        }
    } finally {
        connection.disconnect()
    }
}
