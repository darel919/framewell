package app.framewell.ml

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.put
import kotlinx.serialization.serializer

internal class InferenceTiming(private val startedAtMs: Long) {
    private var runs: List<InferenceRun> = emptyList()

    @Synchronized
    fun record(startMs: Long, endMs: Long) {
        runs = askCore("diagnostics", "timingRecord") {
            put("runs", encodeRuns(runs))
            put("startMs", startMs)
            put("endMs", endMs)
        }.let { CoreJson.format.decodeFromJsonElement(runsSerializer, it) }
    }

    @Synchronized
    fun busyPercent(nowMs: Long): Float? = askCore("diagnostics", "timingBusy") {
        put("runs", encodeRuns(runs))
        put("startedAtMs", startedAtMs)
        put("nowMs", nowMs)
    }.let { CoreJson.format.decodeFromJsonElement(serializer<Float?>(), it) }
}

@Serializable
internal data class InferenceRun(val startMs: Long, val endMs: Long)

private val runsSerializer = ListSerializer(InferenceRun.serializer())

private fun encodeRuns(runs: List<InferenceRun>): JsonElement =
    CoreJson.format.encodeToJsonElement(runsSerializer, runs)
