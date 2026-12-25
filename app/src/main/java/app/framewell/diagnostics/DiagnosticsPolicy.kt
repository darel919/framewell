package app.framewell.diagnostics

object DiagnosticsPolicy {
    const val RETENTION_DAYS = 7
    const val RETENTION_MILLIS = RETENTION_DAYS * 24L * 60 * 60 * 1000
    const val MAX_LOG_BYTES = 20L * 1024 * 1024
    const val SEGMENT_BYTES = MAX_LOG_BYTES / 2
    const val MAX_MESSAGE_CHARS = 4_000
    const val MAX_CRASH_MESSAGE_CHARS = 512
    const val LOW_MEMORY_EXITS_BEFORE_HOLD = 2
}
