package app.framewell.color.autocorrect

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.MediaColour

internal object AutoColorAnalyzer {
    fun analyze(frames: List<IntArray>): AutoColorOutcome {
        val reply = CoreJson.unwrap(AutoColorNative.analyze(frames.toTypedArray()))
        return CoreJson.format.decodeFromJsonElement(AutoColorOutcome.serializer(), reply)
    }

    fun support(colour: MediaColour?): AutoColorSupport {
        val reply = askCore("color", "autoColorSupport") {
            colour?.let { put("colour", CoreJson.format.encodeToJsonElement(MediaColour.serializer(), it)) }
        }
        return CoreJson.format.decodeFromJsonElement(AutoColorSupport.serializer(), reply)
    }
}
