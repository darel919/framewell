package app.framewell.audio.analysis

import app.framewell.engine.NativeCore

internal object AudioAnalysisNative {
    private val core = NativeCore

    external fun estimateSync(reference: FloatArray, target: FloatArray, request: String): String
    external fun detectSilences(values: FloatArray, request: String): String
    external fun sampleEnvelope(peaks: FloatArray, request: String): FloatArray
}
