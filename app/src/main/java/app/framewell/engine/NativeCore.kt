package app.framewell.engine

import app.framewell.playback.AudioFiles
import app.framewell.playback.PreviewFiles

object NativeCore {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun openSession(directory: String, defaultName: String): Long
    external fun dispatch(session: Long, requestJson: String): String
    external fun closeSession(session: Long)
    external fun call(requestJson: String): String
    external fun openGlSurface(
        surface: android.view.Surface?,
        projectJson: String,
        width: Int,
        height: Int,
        proxies: Boolean,
        effects: Boolean,
        zeroCopy: Boolean,
        hdr: Boolean,
    )
    external fun updateOpenGl(width: Int, height: Int, proxies: Boolean, effects: Boolean)
    external fun openSources(): Long
    external fun releaseSources(sources: Long)
    external fun closeSources(sources: Long)
    external fun drawOpenGl(timeUs: Long, sources: Long, origin: PreviewFiles): Boolean
    external fun openGlHdrDrawn(): Boolean
    external fun takePreviewCopyWarning(): Boolean
    external fun closeOpenGl()
    external fun gradeUnavailable(): String
    external fun softwareFrame(
        projectJson: String, timeUs: Long, useProxies: Boolean, outputHeight: Int,
        sources: Long, origin: PreviewFiles, hdr: Int,
    ): LongArray
    external fun retainSoftwareFrame(frame: Long): Long
    external fun releaseSoftwareFrame(frame: Long)
    external fun copySoftwareFrame(frame: Long): IntArray
    external fun configureMatting(directory: String)
    external fun openMatting(mediaJson: String): LongArray
    external fun mattingInput(handle: Long, origin: PreviewFiles, route: String): FloatArray
    external fun npuOutputAgrees(reference: FloatArray, candidate: FloatArray): Boolean
    external fun appendMatting(handle: Long, mask: FloatArray)
    external fun finishMatting(handle: Long): String
    external fun closeMatting(handle: Long)
    external fun inspectSoftwareFrame(projectJson: String, timeUs: Long, inspectionJson: String, sources: Long, origin: PreviewFiles): IntArray
    external fun masterComparisonFrame(projectJson: String, timeUs: Long, requestJson: String, sources: Long, origin: PreviewFiles): IntArray
    external fun openAudioTransport(projectJson: String, origin: AudioFiles): Long
    external fun playAudioTransport(transport: Long)
    external fun pauseAudioTransport(transport: Long)
    external fun seekAudioTransport(transport: Long, positionUs: Long)
    external fun volumeAudioTransport(transport: Long, volume: Float)
    external fun statusAudioTransport(transport: Long): LongArray
    external fun errorAudioTransport(transport: Long): String
    external fun closeAudioTransport(transport: Long)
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
