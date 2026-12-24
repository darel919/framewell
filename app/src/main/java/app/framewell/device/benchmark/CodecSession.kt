package app.framewell.device.benchmark

import android.media.MediaCodec
import android.media.MediaFormat
import java.io.IOException

internal fun <T> withCodec(
    create: () -> MediaCodec,
    format: MediaFormat,
    flags: Int,
    block: (MediaCodec) -> T,
): T {
    val codec = try {
        create()
    } catch (error: IOException) {
        throw BenchmarkUnavailableException("H.264 codec is not available", error)
    }
    try {
        configure(codec, format, flags)
        codec.start()
        return block(codec)
    } finally {
        codec.release()
    }
}

private fun configure(codec: MediaCodec, format: MediaFormat, flags: Int) {
    try {
        codec.configure(format, null, null, flags)
    } catch (error: IllegalArgumentException) {
        throw BenchmarkUnavailableException("H.264 configuration was rejected", error)
    }
}
