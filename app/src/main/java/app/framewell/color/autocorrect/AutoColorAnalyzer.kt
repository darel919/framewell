package app.framewell.color.autocorrect

import app.framewell.engine.CoreJson

internal object AutoColorAnalyzer {
    fun analyze(frames: List<IntArray>): AutoColorOutcome {
        val reply = CoreJson.unwrap(AutoColorNative.analyze(frames.toTypedArray()))
        return CoreJson.format.decodeFromJsonElement(AutoColorOutcome.serializer(), reply)
    }
}
