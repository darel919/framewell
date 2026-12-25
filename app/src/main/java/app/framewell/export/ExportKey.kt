package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Rate
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject

internal fun exportKey(
    snapshotSha256: String,
    preset: ExportPreset,
    audioOnly: Boolean,
    startUs: Long,
    endUs: Long?,
): String {
    val identity = askCore("export", "exportIdentity") {
        put("snapshotSha256", snapshotSha256)
        putPreset(preset)
        put("audioOnly", audioOnly)
        put("startUs", startUs)
        put("endUs", endUs)
    }
    return sha256Of(CoreJson.string(identity).toByteArray(Charsets.UTF_8))
}

private fun JsonObjectBuilder.putPreset(preset: ExportPreset) {
    putJsonObject("preset") {
        put("id", preset.id)
        put("videoMime", preset.videoMime)
        put("videoBitrate", preset.videoBitrate)
        put("frameRate", CoreJson.format.encodeToJsonElement(Rate.serializer(), preset.frameRate))
        put("hdr", preset.hdr)
        put("shortEdge", preset.shortEdge)
        put("delivery", preset.delivery?.id)
    }
}
