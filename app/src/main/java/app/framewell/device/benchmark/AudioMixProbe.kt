package app.framewell.device.benchmark

import app.framewell.model.AudioEffect
import app.framewell.render.audio.NativeAudioChain
import kotlin.math.PI
import kotlin.math.sin

internal class AudioMixProbe {
    fun costPerTrack(): Float {
        val chains = mutableListOf<NativeAudioChain>()
        try {
            repeat(PROBE_TRACKS) { chains += openChain() }
            return timeMix(chains)
        } finally {
            chains.forEach(NativeAudioChain::close)
        }
    }

    private fun openChain(): NativeAudioChain = try {
        NativeAudioChain.open(probeEffects, SAMPLE_RATE)
            ?: throw BenchmarkUnavailableException("No audio chain for the mix probe")
    } catch (error: IllegalStateException) {
        throw BenchmarkUnavailableException("Native audio chain could not be created", error)
    }

    private fun timeMix(chains: List<NativeAudioChain>): Float {
        val tracks = List(chains.size) { probeTrack(it) }
        val mix = FloatArray(BLOCK_SAMPLES)
        val startedNs = System.nanoTime()
        repeat(BLOCKS) {
            mix.fill(0f)
            chains.forEachIndexed { index, chain ->
                chain.process(tracks[index], BLOCK_SAMPLES)
                addInto(mix, tracks[index])
            }
        }
        val elapsedNs = System.nanoTime() - startedNs
        return elapsedNs.toFloat() / (chains.size.toLong() * BLOCKS * BLOCK_NANOS).toFloat()
    }

    private fun addInto(mix: FloatArray, track: FloatArray) {
        for (index in mix.indices) mix[index] += track[index]
    }

    private fun probeTrack(track: Int): FloatArray {
        val frequency = PROBE_FREQUENCY_HZ * (track + 1)
        return FloatArray(BLOCK_SAMPLES) { index ->
            (PROBE_LEVEL * sin(2 * PI * frequency * (index / CHANNELS) / SAMPLE_RATE)).toFloat()
        }
    }

    private companion object {
        const val SAMPLE_RATE = 48_000
        const val CHANNELS = 2
        const val BLOCK_FRAMES = 480
        const val BLOCK_SAMPLES = BLOCK_FRAMES * CHANNELS
        const val NANOS_PER_SECOND = 1_000_000_000L
        const val BLOCK_NANOS = BLOCK_FRAMES * NANOS_PER_SECOND / SAMPLE_RATE
        const val BLOCKS = 500
        const val PROBE_TRACKS = 4
        const val PROBE_FREQUENCY_HZ = 220.0
        const val PROBE_LEVEL = 0.5
        val probeEffects = listOf(AudioEffect.Eq(), AudioEffect.Compressor(), AudioEffect.Limiter())
    }
}
