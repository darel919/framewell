package app.framewell.render.audio

import androidx.media3.common.C
import androidx.media3.common.audio.AudioProcessor.AudioFormat
import androidx.media3.common.audio.AudioProcessor.UnhandledAudioFormatException
import app.framewell.audio.downmix.StereoDownmix
import java.nio.ByteBuffer
import java.nio.ByteOrder

private const val STEREO = 2
private const val PCM16_SCALE = 32768f

internal class StereoFloatConverter {
    var samples = FloatArray(0)
        private set

    private var source = FloatArray(0)
    private var downmix = StereoDownmix.forChannels(STEREO)
    private var downmixChannels = STEREO

    fun convert(input: ByteBuffer, format: AudioFormat): Int {
        val channels = format.channelCount
        val frames = input.remaining() / (channels * bytesPerSample(format.encoding))
        val count = frames * channels
        ensureCapacity(frames * STEREO)
        read(input, format.encoding, count)
        if (channels == STEREO) source.copyInto(samples, 0, 0, count) else mixerFor(channels).mixInto(source, frames, samples)
        input.position(input.limit())
        return frames
    }

    private fun read(input: ByteBuffer, encoding: Int, count: Int) {
        if (source.size < count) source = FloatArray(count)
        val pcm = input.order(ByteOrder.nativeOrder())
        if (encoding == C.ENCODING_PCM_FLOAT) {
            pcm.asFloatBuffer().get(source, 0, count)
        } else {
            val shorts = pcm.asShortBuffer()
            for (index in 0 until count) source[index] = shorts.get(index) / PCM16_SCALE
        }
    }

    private fun mixerFor(channels: Int): StereoDownmix {
        if (channels != downmixChannels) {
            downmix = StereoDownmix.forChannels(channels)
            downmixChannels = channels
        }
        return downmix
    }

    private fun ensureCapacity(size: Int) {
        if (samples.size < size) samples = FloatArray(size)
    }

    companion object {
        fun outputFormat(input: AudioFormat): AudioFormat {
            val supportedEncoding = input.encoding == C.ENCODING_PCM_16BIT || input.encoding == C.ENCODING_PCM_FLOAT
            if (input.channelCount < 1 || !supportedEncoding) {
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
