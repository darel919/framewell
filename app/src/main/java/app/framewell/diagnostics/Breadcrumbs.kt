package app.framewell.diagnostics

import kotlinx.serialization.Serializable

@Serializable
enum class ExportPhase { IDLE, RUNNING, PAUSED, BLOCKED, FAILED, DONE }

@Serializable
data class Breadcrumbs(
    val buildId: String,
    val sessionId: String,
    val projectId: String? = null,
    val openedProject: Boolean = false,
    val sequenceId: String? = null,
    val jobId: String? = null,
    val revision: Long = 0L,
    val exportPhase: ExportPhase = ExportPhase.IDLE,
)
