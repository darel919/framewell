package app.framewell.diagnostics

import android.app.Application
import java.io.File
import java.io.OutputStream
import java.io.OutputStreamWriter
import java.io.Writer
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import kotlinx.serialization.SerializationException
import kotlinx.serialization.Serializable
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.encodeToString

@Serializable
internal data class DiagnosticsSummary(
    val exportedAt: Long,
    val sessionId: String,
    val retentionDays: Int,
    val maxLogBytes: Long,
    val skippedLogLines: Int,
    val device: DeviceSnapshot,
    val lastExit: LastExit?,
    val breadcrumbs: Breadcrumbs,
)

internal class DiagnosticsExport(
    private val application: Application,
    private val layout: DiagnosticsLayout,
    private val ring: LogRing,
    private val breadcrumbs: BreadcrumbStore,
    private val sessionId: String,
    private val lastExit: JsonFile<LastExit>,
) {
    fun writeTo(output: OutputStream) {
        ZipOutputStream(output).use { zip ->
            val now = System.currentTimeMillis()
            val skipped = zip.entry(LOGS_ENTRY) { writeRecentLogs(it, now - DiagnosticsPolicy.RETENTION_MILLIS) }
            zip.entry(SUMMARY_ENTRY) { it.write(diagnosticsJson.encodeToString(summaryFor(now, skipped))) }
            zip.copyIfPresent(CRASH_ENTRY, layout.crash)
            zip.copyIfPresent(TRACE_ENTRY, layout.exitTrace)
        }
    }

    private fun summaryFor(now: Long, skipped: Int): DiagnosticsSummary = DiagnosticsSummary(
        exportedAt = now,
        sessionId = sessionId,
        retentionDays = DiagnosticsPolicy.RETENTION_DAYS,
        maxLogBytes = DiagnosticsPolicy.MAX_LOG_BYTES,
        skippedLogLines = skipped,
        device = deviceSnapshot(application),
        lastExit = lastExit.read(),
        breadcrumbs = breadcrumbs.current,
    )

    private fun writeRecentLogs(writer: Writer, cutoff: Long): Int = ring.readLines { lines ->
        var skipped = 0
        lines.forEach { line ->
            val record = decodeOrNull(line)
            if (record == null) {
                skipped++
            } else if (record.time >= cutoff) {
                writer.append(line).append('\n')
            }
        }
        skipped
    }

    private fun decodeOrNull(line: String): LogRecord? = try {
        diagnosticsJson.decodeFromString<LogRecord>(line)
    } catch (error: SerializationException) {
        null
    }

    private fun ZipOutputStream.copyIfPresent(name: String, file: File) {
        if (!file.isFile) return
        putNextEntry(ZipEntry(name))
        file.inputStream().use { input -> input.copyTo(this) }
        closeEntry()
    }

    private inline fun <T> ZipOutputStream.entry(name: String, body: (Writer) -> T): T {
        putNextEntry(ZipEntry(name))
        val writer = OutputStreamWriter(this, Charsets.UTF_8)
        val result = body(writer)
        writer.flush()
        closeEntry()
        return result
    }

    private companion object {
        const val LOGS_ENTRY = "logs.jsonl"
        const val SUMMARY_ENTRY = "summary.json"
        const val CRASH_ENTRY = "crash.json"
        const val TRACE_ENTRY = "exit-trace.txt"
    }
}
