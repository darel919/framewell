package app.framewell.device.response.history

import app.framewell.device.PressureLevel
import app.framewell.device.response.policy.PressureResponse
import app.framewell.diagnostics.Redactor

internal data class PressureHistoryRecord(
    val atMs: Long,
    val level: PressureLevel,
    val score: Float,
    val responses: Set<PressureResponse>,
    val note: String = "",
)

internal object PressureHistoryExport {
    private val relativePath = Regex("(?<![\\w:/.~-])(?:[\\w.~-]+/)+[\\w.~-]+\\.\\w{1,5}\\b")

    fun export(records: List<PressureHistoryRecord>): String {
        val lines = listOf("Pressure history: ${records.size} records") + records.map(::line)
        return redact(lines.joinToString("\n"))
    }

    private fun line(record: PressureHistoryRecord): String {
        val responses = record.responses.sorted().joinToString(",") { it.name }.ifEmpty { "none" }
        return listOf(
            "${record.atMs} ms",
            record.level.name,
            "score ${record.score}",
            "responses $responses",
            record.note,
        ).filter { it.isNotBlank() }.joinToString(" | ")
    }

    private fun redact(text: String): String = relativePath.replace(Redactor.redact(text), "<path>")
}
