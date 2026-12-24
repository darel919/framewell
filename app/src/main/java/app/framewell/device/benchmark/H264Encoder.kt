package app.framewell.device.benchmark

import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaFormat
import java.nio.ByteBuffer

internal class EncodedFrame(val bytes: ByteArray, val flags: Int, val ptsUs: Long)

internal class EncodeResult(val frames: List<EncodedFrame>, val fps: Float)

internal object H264Encoder {
    fun encode(): EncodeResult {
        val clip = TestClip()
        return withCodec(
            create = { MediaCodec.createEncoderByType(TestClip.MIME) },
            format = encoderFormat(),
            flags = MediaCodec.CONFIGURE_FLAG_ENCODE,
        ) { codec -> runEncode(codec, clip) }
    }

    private fun encoderFormat(): MediaFormat =
        MediaFormat.createVideoFormat(TestClip.MIME, TestClip.WIDTH, TestClip.HEIGHT).apply {
            setInteger(MediaFormat.KEY_COLOR_FORMAT, MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Flexible)
            setInteger(MediaFormat.KEY_BIT_RATE, BIT_RATE)
            setInteger(MediaFormat.KEY_FRAME_RATE, TestClip.FPS)
            setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 1)
        }

    private fun runEncode(codec: MediaCodec, clip: TestClip): EncodeResult {
        val frames = mutableListOf<EncodedFrame>()
        val inputs = (0 until TestClip.FRAME_COUNT).asSequence().map { index ->
            PumpInput(ptsUs = index * FRAME_DURATION_US, flags = 0) { buffer -> clip.writeFrame(buffer, index) }
        }.iterator()
        val startNanos = System.nanoTime()
        CodecPump(codec, inputs) { buffer, info -> frames += toEncodedFrame(buffer, info) }.run()
        val seconds = (System.nanoTime() - startNanos) / NANOS_PER_SECOND
        return EncodeResult(frames, TestClip.FRAME_COUNT / seconds)
    }

    private fun toEncodedFrame(buffer: ByteBuffer, info: MediaCodec.BufferInfo): EncodedFrame {
        val view = buffer.duplicate()
        view.limit(info.offset + info.size)
        view.position(info.offset)
        val bytes = ByteArray(info.size)
        view.get(bytes)
        return EncodedFrame(bytes, info.flags, info.presentationTimeUs)
    }

    private const val BIT_RATE = 4_000_000
    private const val FRAME_DURATION_US = 1_000_000L / TestClip.FPS
    private const val NANOS_PER_SECOND = 1_000_000_000f
}
