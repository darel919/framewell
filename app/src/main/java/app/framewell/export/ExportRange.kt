package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Rate
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

@Serializable
data class ExportRange(val startUs: Long, val endUs: Long) {
    val durationUs: Long get() = endUs - startUs

    fun snappedTo(rate: Rate, sequenceDurationUs: Long): ExportRange {
        val data = askCore("export", "snapRange") {
            put("range", CoreJson.format.encodeToJsonElement(ExportRange.serializer(), this@ExportRange))
            put("rate", CoreJson.format.encodeToJsonElement(Rate.serializer(), rate))
            put("sequenceDurationUs", sequenceDurationUs)
        }
        return CoreJson.format.decodeFromJsonElement(ExportRange.serializer(), data)
    }

    companion object {
        fun wholeOf(durationUs: Long): ExportRange = ExportRange(0L, durationUs)
    }
}
