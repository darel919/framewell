package app.framewell.diagnostics

import android.util.Log
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.io.IOException
import java.nio.file.Files
import java.util.concurrent.Callable
import java.util.concurrent.ExecutionException
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

internal class LogRing(private val directory: File) {
    private val segments = listOf(File(directory, "log-0.jsonl"), File(directory, "log-1.jsonl"))
    private val worker: ExecutorService = Executors.newSingleThreadExecutor { task ->
        Thread(task, WORKER_NAME).apply { isDaemon = true }
    }
    private var active = segments.first()

    init {
        worker.execute { active = newestSegment() }
    }

    fun recover(cutoffMillis: Long) {
        worker.execute { guardedIo { repairAll(cutoffMillis) } }
    }

    fun append(line: String) {
        worker.execute { guardedIo { write(line) } }
    }

    fun <T> readLines(read: (Sequence<String>) -> T): T = onWorker {
        val streams = mutableListOf<FileInputStream>()
        try {
            oldestFirst().forEach { streams += FileInputStream(it) }
            read(streams.asSequence().flatMap { it.bufferedReader().lineSequence() })
        } finally {
            streams.forEach(FileInputStream::close)
        }
    }

    fun clear() {
        onWorker { segments.forEach { Files.deleteIfExists(it.toPath()) } }
    }

    private fun repairAll(cutoffMillis: Long) {
        segments.filter(File::isFile).forEach { segment ->
            if (DiagnosticsPolicy.segmentExpired(segment.lastModified(), cutoffMillis)) {
                Files.deleteIfExists(segment.toPath())
            } else {
                LogPruner.repair(segment, cutoffMillis)
            }
        }
        active = newestSegment()
    }

    private fun write(line: String) {
        val bytes = "$line\n".toByteArray(Charsets.UTF_8)
        directory.mkdirs()
        if (DiagnosticsPolicy.rotates(active.length(), bytes.size.toLong())) rotate()
        FileOutputStream(active, true).use { it.write(bytes) }
    }

    private fun rotate() {
        active = segments.first { it != active }
        Files.deleteIfExists(active.toPath())
    }

    private fun newestSegment(): File =
        segments.filter(File::isFile).maxByOrNull(File::lastModified) ?: segments.first()

    private fun oldestFirst(): List<File> = segments.filter(File::isFile).sortedBy(File::lastModified)

    private fun <T> onWorker(block: () -> T): T = try {
        worker.submit(Callable { block() }).get()
    } catch (failure: ExecutionException) {
        throw failure.cause ?: failure
    }

    private inline fun guardedIo(block: () -> Unit) {
        try {
            block()
        } catch (failure: IOException) {
            Log.e(TAG, "Diagnostic log file operation failed", failure)
        }
    }

    private companion object {
        const val TAG = "Diagnostics"
        const val WORKER_NAME = "framewell-diagnostics"
    }
}
