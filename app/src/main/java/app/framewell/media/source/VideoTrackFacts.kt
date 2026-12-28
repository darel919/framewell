package app.framewell.media.source

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.MediaColour
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.nullable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

@Serializable
internal data class VideoTrackFacts(
    val mime: String,
    val profile: Int?,
    val colourStandard: Int?,
    val colourTransfer: Int?,
    val colourRange: Int?,
    val rotation: Int? = null,
) {
    fun describe(): String = ask("describeVideoTrack").jsonPrimitive.content

    fun colour(): MediaColour? =
        CoreJson.format.decodeFromJsonElement(MediaColour.serializer().nullable, ask("videoTrackColour"))

    private fun ask(op: String): JsonElement = askCore("media", op) {
        put("mime", mime)
        put("profile", profile)
        put("colourStandard", colourStandard)
        put("colourTransfer", colourTransfer)
        put("colourRange", colourRange)
    }
}
