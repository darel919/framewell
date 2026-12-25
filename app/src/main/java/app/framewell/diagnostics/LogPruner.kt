package app.framewell.diagnostics

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.publishFrom
import java.io.BufferedWriter
import java.io.File
import java.io.FileOutputStream
import java.io.OutputStreamWriter
import java.io.RandomAccessFile
import java.nio.file.Files
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

@Serializable
internal enum class LineFate { RETAINED, EXPIRED, MALFORMED }

internal object LogPruner {
    private const val REPAIR_SUFFIX = ".repair"

    fun fate(line: String, cutoffMillis: Long): LineFate = askCore("diagnostics", "lineFate") {
        put("line", line)
        put("cutoffMs", cutoffMillis)
    }.let { CoreJson.format.decodeFromJsonElement(LineFate.serializer(), it) }

    fun repair(segment: File, cutoffMillis: Long) {
        if (!segment.isFile) return
        val terminated = endsWithNewline(segment)
        val temp = File(segment.path + REPAIR_SUFFIX)
        try {
            val dropped = copyRetained(segment, temp, cutoffMillis)
            if (publishes(dropped, terminated)) segment.publishFrom(temp)
        } finally {
            Files.deleteIfExists(temp.toPath())
        }
    }

    private fun publishes(dropped: Int, terminated: Boolean): Boolean =
        askCore("diagnostics", "repairPublishes") {
            put("dropped", dropped)
            put("terminated", terminated)
        }.jsonPrimitive.boolean

    private fun copyRetained(source: File, target: File, cutoffMillis: Long): Int {
        var dropped = 0
        BufferedWriter(OutputStreamWriter(FileOutputStream(target), Charsets.UTF_8)).use { out ->
            source.bufferedReader().useLines { lines ->
                lines.forEach { line ->
                    if (fate(line, cutoffMillis) == LineFate.RETAINED) out.write("$line\n") else dropped++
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
