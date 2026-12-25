package app.framewell.engine

object NativeCore {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun openSession(directory: String, defaultName: String): Long
    external fun dispatch(session: Long, requestJson: String): String
    external fun closeSession(session: Long)
    external fun call(requestJson: String): String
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
    // Preview clip decode (Rust MediaExtractor and MediaCodec). The caller keeps the file
    // descriptor open for the life of the clip.
    external fun openClipFd(fd: Int, offset: Long, length: Long): Long
    external fun closeClip(decoder: Long)
    external fun attachSurface(surface: android.view.Surface): Long
    external fun detachSurface(window: Long)
    external fun openCompositor(renderer: String): Long
    external fun closeCompositor(compositor: Long)
    external fun presentClipStack(
        compositor: Long,
        decoders: LongArray,
        blendCodes: IntArray,
        positionUs: Long,
        window: Long,
    ): String
}
