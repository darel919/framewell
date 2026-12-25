package app.framewell.diagnostics

import app.framewell.media.publishFrom
import java.io.BufferedWriter
import java.io.File
import java.io.FileOutputStream
import java.io.OutputStreamWriter
import java.io.RandomAccessFile
import java.nio.file.Files
import kotlinx.serialization.SerializationException

internal object LogPruner {
    private const val REPAIR_SUFFIX = ".repair"

    fun retains(line: String, cutoffMillis: Long): Boolean = try {
        diagnosticsJson.decodeFromString<LogRecord>(line).time >= cutoffMillis
    } catch (malformed: SerializationException) {
        false
    }

    fun repair(segment: File, cutoffMillis: Long) {
        if (!segment.isFile) return
        val terminated = endsWithNewline(segment)
        val temp = File(segment.path + REPAIR_SUFFIX)
        try {
            val dropped = copyRetained(segment, temp, cutoffMillis)
            if (dropped > 0 || !terminated) segment.publishFrom(temp)
        } finally {
            Files.deleteIfExists(temp.toPath())
        }
    }

    private fun copyRetained(source: File, target: File, cutoffMillis: Long): Int {
        var dropped = 0
        BufferedWriter(OutputStreamWriter(FileOutputStream(target), Charsets.UTF_8)).use { out ->
            source.bufferedReader().useLines { lines ->
                lines.forEach { line ->
                    if (retains(line, cutoffMillis)) out.write("$line\n") else dropped++
                }
            }
        }
        return dropped
    }

    private fun endsWithNewline(file: File): Boolean {
        if (file.length() == 0L) return true
        return RandomAccessFile(file, "r").use { reader ->
            reader.seek(reader.length() - 1)
            reader.read() == '\n'.code
        }
    }
}
