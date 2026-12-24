package app.framewell.media.decode

import android.media.AudioFormat
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.sqrt
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

private const val SIX_CHANNELS = 6
private const val TOLERANCE = 1e-5f
private val MINUS_3_DB = sqrt(0.5f)

private const val FRONT_LEFT = 0
private const val FRONT_RIGHT = 1
private const val CENTRE = 2
private const val LFE = 3
private const val BACK_LEFT = 4
private const val BACK_RIGHT = 5

class PcmSamplesDownmixTest {
    @Test
    fun sixChannelCentreAndSurroundsReachTheStereoMixWhileLfeIsDropped() {
        val front = mixOf(FRONT_LEFT)
        val centre = mixOf(CENTRE)
        val backLeft = mixOf(BACK_LEFT)
        val backRight = mixOf(BACK_RIGHT)
        val lfe = mixOf(LFE)

        assertTrue(centre.first > 0f)
        assertEquals(centre.first, centre.second, TOLERANCE)
        assertEquals(MINUS_3_DB, centre.first / front.first, TOLERANCE)
        assertTrue(backLeft.first > 0f)
        assertEquals(0f, backLeft.second, 0f)
        assertTrue(backRight.second > 0f)
        assertEquals(0f, backRight.first, 0f)
        assertEquals(0f, lfe.first, 0f)
        assertEquals(0f, lfe.second, 0f)
    }

    @Test
    fun fullScaleSixChannelInputMixesToFullScaleWithoutOvershoot() {
        val loud = stereoOf(FloatArray(SIX_CHANNELS) { 1f })
        val quiet = stereoOf(FloatArray(SIX_CHANNELS) { -1f })

        assertEquals(1f, loud.first, TOLERANCE)
        assertEquals(1f, loud.second, TOLERANCE)
        assertEquals(-1f, quiet.first, TOLERANCE)
        assertEquals(-1f, quiet.second, TOLERANCE)
    }

    private fun mixOf(channel: Int): Pair<Float, Float> =
        stereoOf(FloatArray(SIX_CHANNELS).also { it[channel] = 1f })

    private fun stereoOf(frame: FloatArray): Pair<Float, Float> {
        val buffer = ByteBuffer.allocate(frame.size * Float.SIZE_BYTES).order(ByteOrder.nativeOrder())
        buffer.asFloatBuffer().put(frame)
        val stereo = PcmSamples(channels = SIX_CHANNELS, encoding = AudioFormat.ENCODING_PCM_FLOAT).toStereo(buffer)
        return stereo[0] to stereo[1]
    }
}
