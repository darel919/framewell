package app.framewell.media.source

import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import android.os.SystemClock
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

private const val PROBE_MILLIS = 350L
private const val BUFFER_WAIT_US = 5_000L

internal fun probeDecoderColour(extractor: MediaExtractor, format: MediaFormat, mime: String): JsonObject? =
    runCatching {
        val codec = MediaCodec.createDecoderByType(mime)
        try {
            codec.configure(format, null, null, 0)
            codec.start()
            observeDecodedFrame(codec, extractor)
        } finally {
            codec.release()
        }
    }.getOrNull()

private fun observeDecodedFrame(codec: MediaCodec, extractor: MediaExtractor): JsonObject? {
    val deadline = SystemClock.elapsedRealtime() + PROBE_MILLIS
    val info = MediaCodec.BufferInfo()
    var endOfInput = false
    while (SystemClock.elapsedRealtime() < deadline) {
        if (!endOfInput) endOfInput = feedDecoder(codec, extractor)
        val output = codec.dequeueOutputBuffer(info, BUFFER_WAIT_US)
        if (output >= 0) {
            try {
                if (info.size > 0) return readFrameFormat(codec, output)
                if (info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM != 0) return null
            } finally {
                codec.releaseOutputBuffer(output, false)
            }
        }
    }
    return null
}

private fun feedDecoder(codec: MediaCodec, extractor: MediaExtractor): Boolean {
    val input = codec.dequeueInputBuffer(BUFFER_WAIT_US)
    if (input < 0) return false
    val buffer = checkNotNull(codec.getInputBuffer(input))
    val size = extractor.readSampleData(buffer, 0)
    if (size < 0) {
        codec.queueInputBuffer(input, 0, 0, 0, MediaCodec.BUFFER_FLAG_END_OF_STREAM)
        return true
    }
    codec.queueInputBuffer(input, 0, size, extractor.sampleTime, 0)
    extractor.advance()
    return false
}

private fun readFrameFormat(codec: MediaCodec, output: Int): JsonObject? {
    val format = codec.getOutputFormat(output)
    val pixelFormat = codec.getOutputImage(output)?.use { it.format } ?: return null
    return buildJsonObject {
        put("format", format.colourFacts())
        put("pixelFormat", pixelFormat)
    }
}
