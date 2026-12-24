package app.framewell.media.decode

import app.framewell.audio.downmix.StereoDownmix
import android.media.AudioFormat
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.nio.ShortBuffer

internal class PcmSamples(channels: Int, private val encoding: Int) {
    private val downmix = StereoDownmix.forChannels(channels)

    fun toStereo(buffer: ByteBuffer): FloatArray = downmix.toStereo(readFloats(buffer))

    private fun readFloats(buffer: ByteBuffer): FloatArray {
        val ordered = buffer.order(ByteOrder.nativeOrder())
        return when (encoding) {
            AudioFormat.ENCODING_PCM_FLOAT -> readFloatSamples(ordered.asFloatBuffer())
            AudioFormat.ENCODING_PCM_16BIT -> readShortSamples(ordered.asShortBuffer())
            else -> throw IllegalStateException("Unsupported PCM encoding $encoding")
        }
    }

    private fun readFloatSamples(floats: FloatBuffer): FloatArray = FloatArray(floats.remaining()) { floats.get() }

    private fun readShortSamples(shorts: ShortBuffer): FloatArray =
        FloatArray(shorts.remaining()) { shorts.get().toFloat() / SHORT_SCALE }

    private companion object {
        const val SHORT_SCALE = 32_768f
    }
}
