package app.framewell.diagnostics

import android.os.SystemClock
import android.util.Log
import java.io.IOException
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
            message = Redactor.redact(message.take(DiagnosticsPolicy.MAX_MESSAGE_CHARS)),
        )
        try {
            ring.append(diagnosticsJson.encodeToString(record))
        } catch (error: IOException) {
            Log.e(TAG, "Diagnostic record not persisted from $subsystem", error)
        }
    }

    private companion object {
        const val TAG = "Diagnostics"
    }
}
