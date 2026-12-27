package app.framewell.ml.matting

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.BackgroundMatte
import app.framewell.model.Media
import java.io.File
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.put

@Serializable
internal data class MattingModel(val name: String, val url: String, val bytes: Long, val ready: Boolean)

@Serializable
internal data class MattingStatus(val eligible: Boolean, val ready: Boolean)

@Serializable
internal data class MattingResult(val matte: BackgroundMatte, val edgeFlicker: Double? = null)

internal fun mattingModel(directory: File): MattingModel = CoreJson.format.decodeFromJsonElement(
    MattingModel.serializer(),
    askCore("matting", "modelStatus") { put("directory", directory.path) },
)

internal fun verifyMattingModel(file: File) {
    askCore("matting", "verifyModel") { put("path", file.path) }
}

internal fun mattingStatus(media: Media, matte: BackgroundMatte?): MattingStatus =
    CoreJson.format.decodeFromJsonElement(
        MattingStatus.serializer(),
        askCore("matting", "status") {
            put("media", CoreJson.format.encodeToJsonElement(Media.serializer(), media))
            put("matte", matte?.let { CoreJson.format.encodeToJsonElement(BackgroundMatte.serializer(), it) } ?: JsonNull)
        },
    )
