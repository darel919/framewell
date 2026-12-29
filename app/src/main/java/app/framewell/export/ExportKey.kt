package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.model.Rate
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject

internal fun JsonObjectBuilder.putPreset(preset: ExportPreset) {
    putJsonObject("preset") {
        put("id", preset.id)
        put("videoMime", preset.videoMime)
        put("videoBitrate", preset.videoBitrate)
        put("frameRate", CoreJson.format.encodeToJsonElement(Rate.serializer(), preset.frameRate))
        put("hdr", preset.hdr)
        put("shortEdge", preset.shortEdge)
        put("delivery", preset.delivery)
    }
}
