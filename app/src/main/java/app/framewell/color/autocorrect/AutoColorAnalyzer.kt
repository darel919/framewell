package app.framewell.color.autocorrect

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.MediaColour
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal object AutoColorAnalyzer {
    fun analyze(frames: List<IntArray>, colour: MediaColour?): AutoColorOutcome {
        val basis = buildJsonObject {
            put("origin", "source")
            colour?.let { put("colour", CoreJson.format.encodeToJsonElement(MediaColour.serializer(), it)) }
        }
        val reply = CoreJson.unwrap(AutoColorNative.analyze(frames.toTypedArray(), basis.toString()))
        return CoreJson.format.decodeFromJsonElement(AutoColorOutcome.serializer(), reply)
    }

    fun support(colour: MediaColour?): AutoColorSupport {
        val reply = askCore("color", "autoColorSupport") {
            colour?.let { put("colour", CoreJson.format.encodeToJsonElement(MediaColour.serializer(), it)) }
        }
        return CoreJson.format.decodeFromJsonElement(AutoColorSupport.serializer(), reply)
    }
}
