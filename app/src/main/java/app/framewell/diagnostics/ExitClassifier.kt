package app.framewell.diagnostics

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.Serializable

@Serializable
internal data class ExitEvidence(
    val uncaughtMarker: Boolean,
    val reason: Int?,
    val cleanShutdown: Boolean,
    val apiLevel: Int,
)

internal fun classifyExit(evidence: ExitEvidence): ExitCause = askCore("diagnostics", "classifyExit") {
    put("evidence", CoreJson.format.encodeToJsonElement(ExitEvidence.serializer(), evidence))
}.let { CoreJson.format.decodeFromJsonElement(ExitCause.serializer(), it) }
