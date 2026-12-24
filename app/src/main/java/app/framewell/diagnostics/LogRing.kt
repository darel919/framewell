package app.framewell.diagnostics

import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.io.RandomAccessFile
import java.nio.file.Files

internal class LogRing(private val directory: File) {
    private val segments = listOf(File(directory, "log-0.jsonl"), File(directory, "log-1.jsonl"))
    private val lock = Any()
    private var active = newestSegment()

    fun recover(cutoffMillis: Long) {
        synchronized(lock) {
            segments.filter { it.isFile && it.lastModified() < cutoffMillis }
                .forEach { Files.deleteIfExists(it.toPath()) }
            active = newestSegment()
            terminateTornLine()
        }
    }

    fun append(line: String) {
        val bytes = "$line\n".toByteArray(Charsets.UTF_8)
        synchronized(lock) {
            directory.mkdirs()
            if (active.length() + bytes.size > DiagnosticsPolicy.SEGMENT_BYTES) rotate()
            FileOutputStream(active, true).use { it.write(bytes) }
        }
    }

    fun <T> readLines(read: (Sequence<String>) -> T): T {
        val streams = synchronized(lock) { oldestFirst().map { FileInputStream(it) } }
        return try {
            read(streams.asSequence().flatMap { it.bufferedReader().lineSequence() })
        } finally {
            streams.forEach(FileInputStream::close)
        }
    }

    fun clear() {
        synchronized(lock) { segments.forEach { Files.deleteIfExists(it.toPath()) } }
    }

    private fun rotate() {
        active = segments.first { it != active }
        Files.deleteIfExists(active.toPath())
    }

    private fun newestSegment(): File =
        segments.filter(File::isFile).maxByOrNull(File::lastModified) ?: segments.first()

    private fun oldestFirst(): List<File> = segments.filter(File::isFile).sortedBy(File::lastModified)

    private fun terminateTornLine() {
        if (!active.isFile || active.length() == 0L) return
        val last = RandomAccessFile(active, "r").use { file ->
            file.seek(file.length() - 1)
            file.read()
        }
        if (last != '\n'.code) FileOutputStream(active, true).use { it.write('\n'.code) }
    }
}
