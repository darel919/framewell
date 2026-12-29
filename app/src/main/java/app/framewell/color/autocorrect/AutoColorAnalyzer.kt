package app.framewell.color.autocorrect

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.ColourIntent
import app.framewell.model.Media
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put

internal class AutoColorBasis(val signal: JsonElement?, val master: ColourIntent?)

internal object AutoColorAnalyzer {
    fun basisOf(media: Media, clip: Clip): AutoColorBasis {
        val reply = askCore("interpretation", "inspectInput") {
            put("media", CoreJson.format.encodeToJsonElement(Media.serializer(), media))
            put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), clip))
        }.jsonObject
        val master = reply["master"]?.takeUnless { it is JsonNull }
            ?.let { CoreJson.format.decodeFromJsonElement(ColourIntent.serializer(), it) }
        return AutoColorBasis(reply["effective"]?.jsonObject?.get("signal"), master)
    }

    fun analyze(frames: List<IntArray>, signal: JsonElement?): AutoColorOutcome {
        val basis = buildJsonObject {
            put("origin", "source")
            signal?.let { put("signal", it) }
        }
        val reply = CoreJson.unwrap(AutoColorNative.analyze(frames.toTypedArray(), basis.toString()))
        return CoreJson.format.decodeFromJsonElement(AutoColorOutcome.serializer(), reply)
    }

    fun support(signal: JsonElement?): AutoColorSupport {
        val reply = askCore("color", "autoColorSupport") {
            signal?.let { put("signal", it) }
        }
        return CoreJson.format.decodeFromJsonElement(AutoColorSupport.serializer(), reply)
    }
}
