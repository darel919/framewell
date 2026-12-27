package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Rate
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.builtins.serializer
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.put

@Serializable
internal data class ChunkSpan(val index: Int, val startUs: Long, val endUs: Long) {
    fun playheadAt(fraction: Float): Long = askCore("export", "chunkPlayhead") {
        put("span", CoreJson.format.encodeToJsonElement(ChunkSpan.serializer(), this@ChunkSpan))
        put("fraction", fraction)
    }.jsonPrimitive.long
}

internal fun planChunks(range: ExportRange, rate: Rate, native: Boolean = false): List<ChunkSpan> {
    val data = askCore("export", "planChunks") {
        put("native", native)
        put("range", CoreJson.format.encodeToJsonElement(ExportRange.serializer(), range))
        put("rate", CoreJson.format.encodeToJsonElement(Rate.serializer(), rate))
    }
    return CoreJson.format.decodeFromJsonElement(ListSerializer(ChunkSpan.serializer()), data)
}

internal fun List<ChunkSpan>.withoutCheckpoints(isCheckpointed: (Int) -> Boolean): List<ChunkSpan> {
    val checkpointed = filter { span -> isCheckpointed(span.index) }.map { span -> span.index }
    val spansJson = CoreJson.format.encodeToJsonElement(ListSerializer(ChunkSpan.serializer()), this)
    val checkpointedJson = CoreJson.format.encodeToJsonElement(ListSerializer(Int.serializer()), checkpointed)
    val data = askCore("export", "pendingChunks") {
        put("spans", spansJson)
        put("checkpointed", checkpointedJson)
    }
    return CoreJson.format.decodeFromJsonElement(ListSerializer(ChunkSpan.serializer()), data)
}
