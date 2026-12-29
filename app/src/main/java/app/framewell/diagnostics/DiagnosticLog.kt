package app.framewell.diagnostics

import android.os.SystemClock
import kotlinx.serialization.encodeToString

internal class DiagnosticLog(private val ring: LogRing, private val sessionId: String) {
    fun record(level: LogLevel, subsystem: String, message: String) {
        val record = LogRecord(
            time = System.currentTimeMillis(),
            elapsed = SystemClock.elapsedRealtime(),
            session = sessionId,
            level = level,
            thread = Thread.currentThread().name,
            subsystem = subsystem,
            message = Redactor.redact(message.take(MAX_MESSAGE_CHARS)),
        )
        ring.append(diagnosticsJson.encodeToString(record))
    }

    private companion object {
        const val MAX_MESSAGE_CHARS = 4_000
    }
}
