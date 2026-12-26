package app.framewell.diagnostics

import kotlinx.serialization.Serializable

@Serializable
enum class LogLevel { INFO, WARN, ERROR }

@Serializable
internal data class LogRecord(
    val time: Long,
    val elapsed: Long,
    val session: String,
    val level: LogLevel,
    val thread: String,
    val subsystem: String,
    val message: String,
)
