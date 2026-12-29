package app.framewell.media.proxy

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import java.io.File
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.put

@Serializable
internal data class Segment(val index: Int, val startUs: Long, val endUs: Long) {
    val lengthUs: Long get() = endUs - startUs
}

internal data class SegmentFile(val file: File, val lengthUs: Long)

internal fun planSegments(durationUs: Long): List<Segment> {
    val plan = askCore("media", "planSegments") { put("durationUs", durationUs) }
    return CoreJson.format.decodeFromJsonElement(ListSerializer(Segment.serializer()), plan)
}
