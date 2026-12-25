package app.framewell.diagnostics

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.put

object DiagnosticsPolicy {
    val RETENTION_DAYS: Int by lazy { readPolicy().retentionDays }
    val MAX_LOG_BYTES: Long by lazy { readPolicy().maxLogBytes }

    internal fun cutoffAt(nowMillis: Long): Long = askCore("diagnostics", "retentionCutoff") {
        put("nowMs", nowMillis)
    }.jsonPrimitive.long

    internal fun segmentExpired(modifiedMillis: Long, cutoffMillis: Long): Boolean =
        askCore("diagnostics", "segmentExpired") {
            put("modifiedMs", modifiedMillis)
            put("cutoffMs", cutoffMillis)
        }.jsonPrimitive.boolean

    internal fun rotates(activeBytes: Long, incomingBytes: Long): Boolean =
        askCore("diagnostics", "rotates") {
            put("activeBytes", activeBytes)
            put("incomingBytes", incomingBytes)
        }.jsonPrimitive.boolean

    private fun readPolicy(): RetentionPolicy = CoreJson.format.decodeFromJsonElement(
        RetentionPolicy.serializer(),
        askCore("diagnostics", "retentionPolicy") {},
    )
}

@Serializable
private data class RetentionPolicy(val retentionDays: Int, val maxLogBytes: Long)
