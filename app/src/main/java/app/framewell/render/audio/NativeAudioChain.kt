package app.framewell.render.audio

import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.model.AudioEffect
import kotlinx.serialization.builtins.ListSerializer

internal class NativeAudioChain private constructor(private var handle: Long) : AutoCloseable {
    val latencyFrames: Int get() = NativeCore.audioChainLatency(handle)

    fun process(samples: FloatArray, sampleCount: Int) {
        NativeCore.processAudio(handle, samples, sampleCount)
    }

    override fun close() {
        if (handle == NO_HANDLE) return
        NativeCore.destroyAudioChain(handle)
        handle = NO_HANDLE
    }

    companion object {
        private const val NO_HANDLE = 0L

        fun open(effects: List<AudioEffect>, sampleRate: Int): NativeAudioChain? {
            if (effects.isEmpty()) return null
            val json = CoreJson.format.encodeToString(ListSerializer(AudioEffect.serializer()), effects)
            val handle = NativeCore.createAudioChain(json, sampleRate)
            check(handle != NO_HANDLE) { "Native audio chain could not be created" }
            return NativeAudioChain(handle)
        }
    }
}
