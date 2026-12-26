package app.framewell.engine

object NativeCore {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun openSession(directory: String, defaultName: String): Long
    external fun dispatch(session: Long, requestJson: String): String
    external fun closeSession(session: Long)
    external fun call(requestJson: String): String
    external fun softwareFrame(projectJson: String, timeUs: Long, sourcePixels: IntArray): IntArray
    external fun listBackups(directory: String): String
    external fun restoreBackup(directory: String, id: Long): String
    external fun createAudioChain(effectsJson: String, sampleRate: Int): Long
    external fun processAudio(chain: Long, samples: FloatArray, length: Int)
    external fun destroyAudioChain(chain: Long)
    external fun audioChainLatency(chain: Long): Int
    external fun envelopeDb(monoSamples: FloatArray, sampleRate: Int, windowMs: Int): FloatArray
    external fun detectBeats(monoSamples: FloatArray, sampleRate: Int): LongArray
    external fun integratedLufs(stereoSamples: FloatArray, sampleRate: Int): Float
    external fun waveformPeaks(monoSamples: FloatArray, framesPerPeak: Int): FloatArray
}
