package app.framewell.render.audio

import androidx.media3.common.C
import androidx.media3.common.audio.AudioProcessor.AudioFormat
import androidx.media3.common.audio.AudioProcessor.UnhandledAudioFormatException
import java.nio.ByteBuffer
import java.nio.ByteOrder

private const val STEREO = 2
private const val PCM16_SCALE = 32768f

internal class StereoFloatConverter {
    var samples = FloatArray(0)
        private set

    fun convert(input: ByteBuffer, format: AudioFormat): Int {
        val channels = format.channelCount
        val frames = input.remaining() / (channels * bytesPerSample(format.encoding))
        ensureCapacity(frames * STEREO)
        val pcm = input.order(ByteOrder.nativeOrder())
        when (format.encoding) {
            C.ENCODING_PCM_16BIT -> {
                val shorts = pcm.asShortBuffer()
                mix(frames, channels) { index -> shorts.get(index) / PCM16_SCALE }
            }
            C.ENCODING_PCM_FLOAT -> {
                val floats = pcm.asFloatBuffer()
                mix(frames, channels) { index -> floats.get(index) }
            }
        }
        input.position(input.limit())
        return frames
    }

    private inline fun mix(frames: Int, channels: Int, sampleAt: (Int) -> Float) {
        for (frame in 0 until frames) {
            val first = frame * channels
            samples[frame * STEREO] = sampleAt(first)
            samples[frame * STEREO + 1] = if (channels == STEREO) sampleAt(first + 1) else samples[frame * STEREO]
        }
    }

    private fun ensureCapacity(size: Int) {
        if (samples.size < size) samples = FloatArray(size)
    }

    companion object {
        fun outputFormat(input: AudioFormat): AudioFormat {
            val supportedEncoding = input.encoding == C.ENCODING_PCM_16BIT || input.encoding == C.ENCODING_PCM_FLOAT
            if (input.channelCount !in 1..STEREO || !supportedEncoding) {
                throw UnhandledAudioFormatException(input)
            }
            return AudioFormat(input.sampleRate, STEREO, C.ENCODING_PCM_16BIT)
        }

        private fun bytesPerSample(encoding: Int): Int = when (encoding) {
            C.ENCODING_PCM_16BIT -> 2
            C.ENCODING_PCM_FLOAT -> 4
            else -> throw UnhandledAudioFormatException(AudioFormat(0, 0, encoding))
        }
    }
}
