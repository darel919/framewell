package app.framewell.diagnostics

import kotlinx.serialization.Serializable

@Serializable
data class LastExit(
    val cause: ExitCause,
    val sessionId: String,
    val startedAt: Long,
    val reason: Int?,
    val exitedAt: Long?,
    val status: Int?,
    val importance: Int?,
    val description: String,
    val hasTrace: Boolean,
    val breadcrumbs: Breadcrumbs? = null,
)
