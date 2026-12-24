package app.framewell.device

import android.content.Context
import android.net.Uri
import app.framewell.device.log.CrashReporter
import app.framewell.device.log.LogRedactor
import java.io.File
import java.io.IOException
import java.nio.file.Files
import java.nio.file.StandardCopyOption
import java.time.Instant
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class LogStore(context: Context) {
    private val appContext = context.applicationContext
    private val directory = File(appContext.filesDir, LOG_DIRECTORY)
    private val current = File(directory, CURRENT_SEGMENT)
    private val previous = File(directory, PREVIOUS_SEGMENT)
    private val crashReport = File(directory, CRASH_REPORT)

    fun record(tag: String, message: String) {
        val line = "${Instant.now()} $tag: $message\n".toByteArray()
        synchronized(LOCK) {
            directory.mkdirs()
            rotateIfFull(line.size)
            current.appendBytes(line)
        }
    }

    fun installCrashReporter() {
        CrashReporter(crashReport).install()
    }

    suspend fun export(destination: Uri, redact: Boolean = true) {
        withContext(Dispatchers.IO) {
            val text = synchronized(LOCK) { segments().joinToString(separator = "") { it.readText() } }
            val body = if (redact) LogRedactor.redact(text) else text
            val output = appContext.contentResolver.openOutputStream(destination, "wt")
                ?: throw IOException("Export destination cannot be opened")
            output.bufferedWriter().use { it.write(body) }
        }
    }

    private fun segments(): List<File> = listOf(previous, current, crashReport).filter { it.isFile }

    private fun rotateIfFull(incomingBytes: Int) {
        if (current.length() == 0L || current.length() + incomingBytes <= MAX_SEGMENT_BYTES) return
        Files.move(current.toPath(), previous.toPath(), StandardCopyOption.REPLACE_EXISTING)
    }

    private companion object {
        val LOCK = Any()
        const val LOG_DIRECTORY = "logs"
        const val CURRENT_SEGMENT = "framewell.log"
        const val PREVIOUS_SEGMENT = "framewell.log.1"
        const val CRASH_REPORT = "last-crash.txt"
        const val MAX_SEGMENT_BYTES = 256L * 1024
    }
}
