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
    val consecutiveLowMemoryExits: Int = 0,
)

internal fun nextLowMemoryStreak(cause: ExitCause, earlier: LastExit?): Int = when {
    cause != ExitCause.LOW_MEMORY -> 0
    earlier != null && earlier.cause == ExitCause.LOW_MEMORY -> earlier.consecutiveLowMemoryExits + 1
    else -> 1
}

internal val LastExit.reopensAutomatically: Boolean
    get() = !cause.isAppFault && consecutiveLowMemoryExits < DiagnosticsPolicy.LOW_MEMORY_EXITS_BEFORE_HOLD
