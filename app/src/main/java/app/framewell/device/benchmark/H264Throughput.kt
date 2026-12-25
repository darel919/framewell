package app.framewell.device.benchmark

import android.media.MediaCodec
import kotlinx.serialization.Serializable

@Serializable
internal data class H264Throughput(val encodeFps: Float, val decodeFps: Float) {
    companion object {
        fun measure(): H264Throughput = try {
            val encoded = H264Encoder.encode()
            H264Throughput(encodeFps = encoded.fps, decodeFps = H264Decoder.decodeFps(encoded.frames))
        } catch (error: MediaCodec.CodecException) {
            throw BenchmarkUnavailableException("H.264 codec failed", error)
        }
    }
}
