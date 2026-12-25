package app.framewell.diagnostics

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class LogPrunerTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun recordsBeforeTheCutoffAreNotRetained() {
        assertFalse(LogPruner.retains(line(time = 99), cutoffMillis = 100))
        assertTrue(LogPruner.retains(line(time = 100), cutoffMillis = 100))
    }

    @Test
    fun truncatedRecordsAreNotRetained() {
        assertFalse(LogPruner.retains(line(time = 500).dropLast(1), cutoffMillis = 0))
    }

    @Test
    fun repairDropsExpiredRecordsAndATornTailAndKeepsTheOrder() {
        val segment = segment(
            line(time = 10, message = "expired") + "\n" +
                line(time = 200, message = "first") + "\n" +
                line(time = 300, message = "second") + "\n" +
                line(time = 400, message = "torn").dropLast(9),
        )
        LogPruner.repair(segment, cutoffMillis = 100)
        assertEquals(line(time = 200, message = "first") + "\n" + line(time = 300, message = "second") + "\n", segment.readText())
    }

    @Test
    fun repairKeepsACompleteRecordThatLostItsNewlineAndTerminatesIt() {
        val segment = segment(line(time = 200, message = "last"))
        LogPruner.repair(segment, cutoffMillis = 100)
        assertEquals(line(time = 200, message = "last") + "\n", segment.readText())
    }

    @Test
    fun repairIsIdempotentAndLeavesNoTemporaryFile() {
        val segment = segment(line(time = 10) + "\n" + line(time = 300) + "\n")
        LogPruner.repair(segment, cutoffMillis = 100)
        LogPruner.repair(segment, cutoffMillis = 100)
        assertEquals(line(time = 300) + "\n", segment.readText())
        assertEquals(listOf(segment.name), folder.root.list()?.toList())
    }

    private fun segment(content: String): File = folder.newFile("log-0.jsonl").also { it.writeText(content) }

    private fun line(time: Long, message: String = "event"): String = diagnosticsJson.encodeToString(
        LogRecord.serializer(),
        LogRecord(
            time = time,
            elapsed = 0L,
            session = "session",
            level = LogLevel.INFO,
            thread = "main",
            subsystem = "test",
            message = message,
        ),
    )
}
