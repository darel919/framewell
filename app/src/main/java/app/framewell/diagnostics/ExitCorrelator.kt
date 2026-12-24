package app.framewell.diagnostics

import app.framewell.media.writeAtomically
import java.io.File
import java.nio.file.Files

internal class ExitCorrelator(
    private val exits: ExitReader,
    private val crashes: JsonFile<CrashMarker>,
    private val lastExit: JsonFile<LastExit>,
    private val traceFile: File,
    private val log: DiagnosticLog,
) {
    fun correlate(previous: SessionMarker) {
        val crashed = crashes.read()?.sessionId == previous.sessionId
        val info = exits.recordFor(previous.pid, previous.startedAt)
        val trace = info?.let(exits::trace)?.let(Redactor::redact)
        val cause = classifyExit(crashed, info?.reason, previous.clean)
        persistTrace(trace)
        lastExit.write(
            LastExit(
                cause = cause,
                sessionId = previous.sessionId,
                startedAt = previous.startedAt,
                reason = info?.reason,
                exitedAt = info?.timestamp,
                status = info?.status,
                importance = info?.importance,
                description = Redactor.redact(info?.description.orEmpty()),
                hasTrace = trace != null,
            ),
        )
        log.record(LogLevel.INFO, SUBSYSTEM, "Previous session ended: ${cause.name}")
    }

    private fun persistTrace(trace: String?) {
        if (trace == null) {
            Files.deleteIfExists(traceFile.toPath())
        } else {
            traceFile.writeAtomically { it.writeText(trace) }
        }
    }

    private companion object {
        const val SUBSYSTEM = "session"
    }
}
