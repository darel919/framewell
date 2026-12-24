package app.framewell.device.benchmark

import android.media.MediaCodec
import android.media.MediaFormat

internal object H264Decoder {
    fun decodeFps(frames: List<EncodedFrame>): Float = withCodec(
        create = { MediaCodec.createDecoderByType(TestClip.MIME) },
        format = MediaFormat.createVideoFormat(TestClip.MIME, TestClip.WIDTH, TestClip.HEIGHT),
        flags = 0,
    ) { codec -> runDecode(codec, frames) }

    private fun runDecode(codec: MediaCodec, frames: List<EncodedFrame>): Float {
        var decoded = 0
        val inputs = frames.asSequence().map { frame ->
            PumpInput(ptsUs = frame.ptsUs, flags = frame.flags) { buffer ->
                buffer.put(frame.bytes)
                frame.bytes.size
            }
        }.iterator()
        val startNanos = System.nanoTime()
        CodecPump(codec, inputs) { _, info -> if (info.size > 0) decoded++ }.run()
        val seconds = (System.nanoTime() - startNanos) / NANOS_PER_SECOND
        return decoded / seconds
    }

    private const val NANOS_PER_SECOND = 1_000_000_000f
}
