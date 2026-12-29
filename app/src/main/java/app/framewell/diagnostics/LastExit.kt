package app.framewell.diagnostics

import app.framewell.engine.askCore
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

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
    val consecutiveAppFaults: Int = 0,
)

internal fun nextAppFaultStreak(cause: ExitCause, earlier: LastExit?, openedProject: Boolean): Int =
    askCore("diagnostics", "nextAppFaultStreak") {
        put("cause", cause.name)
        put("openedProject", openedProject)
        earlier?.let { prior ->
            put("earlier", buildJsonObject { put("consecutiveAppFaults", prior.consecutiveAppFaults) })
        }
    }.jsonPrimitive.int

internal fun nextLowMemoryStreak(cause: ExitCause, earlier: LastExit?): Int =
    askCore("diagnostics", "nextLowMemoryStreak") {
        put("cause", cause.name)
        earlier?.let { prior ->
            put(
                "earlier",
                buildJsonObject {
                    put("cause", prior.cause.name)
                    put("consecutiveLowMemoryExits", prior.consecutiveLowMemoryExits)
                },
            )
        }
    }.jsonPrimitive.int

internal val LastExit.reopensAutomatically: Boolean
    get() = askCore("diagnostics", "reopensAutomatically") {
        put("consecutiveLowMemoryExits", consecutiveLowMemoryExits)
        put("consecutiveAppFaults", consecutiveAppFaults)
    }.jsonPrimitive.boolean
