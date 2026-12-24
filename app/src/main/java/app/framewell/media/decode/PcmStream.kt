package app.framewell.media.decode

import android.media.AudioFormat
import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import java.nio.ByteBuffer

internal class PcmStream(
    private val extractor: MediaExtractor,
    private val trackIndex: Int,
    private val targetRate: Int,
    private val onChunk: (FloatArray) -> Unit,
) {
    private lateinit var samples: PcmSamples
    private lateinit var resampler: StereoResampler

    fun decode(startUs: Long, onOrigin: (Long) -> Unit) {
        extractor.selectTrack(trackIndex)
        if (startUs > 0L) extractor.seekTo(startUs, MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
        onOrigin(extractor.sampleTime.coerceAtLeast(0L))
        val format = extractor.getTrackFormat(trackIndex)
        val codec = MediaCodec.createDecoderByType(checkNotNull(format.getString(MediaFormat.KEY_MIME)))
        try {
            format.setInteger(MediaFormat.KEY_PCM_ENCODING, AudioFormat.ENCODING_PCM_FLOAT)
            codec.configure(format, null, null, 0)
            codec.start()
            pump(codec)
        } finally {
            codec.release()
        }
    }

    private fun pump(codec: MediaCodec) {
        val info = MediaCodec.BufferInfo()
        var inputDone = false
        var outputDone = false
        while (!outputDone) {
            if (!inputDone) inputDone = queueInput(codec)
            outputDone = drainOutput(codec, info)
        }
    }

    private fun queueInput(codec: MediaCodec): Boolean {
        val index = codec.dequeueInputBuffer(TIMEOUT_US)
        if (index < 0) return false
        val buffer = checkNotNull(codec.getInputBuffer(index))
        val size = extractor.readSampleData(buffer, 0)
        if (size < 0) {
            codec.queueInputBuffer(index, 0, 0, 0L, MediaCodec.BUFFER_FLAG_END_OF_STREAM)
            return true
        }
        codec.queueInputBuffer(index, 0, size, extractor.sampleTime, 0)
        extractor.advance()
        return false
    }

    private fun drainOutput(codec: MediaCodec, info: MediaCodec.BufferInfo): Boolean {
        val index = codec.dequeueOutputBuffer(info, TIMEOUT_US)
        if (index == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED) {
            configureOutput(codec.outputFormat)
            return false
        }
        if (index < 0) return false
        if (info.size > 0) emit(checkNotNull(codec.getOutputBuffer(index)), info)
        codec.releaseOutputBuffer(index, false)
        return (info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM) != 0
    }

    private fun configureOutput(format: MediaFormat) {
        samples = PcmSamples(
            channels = format.getInteger(MediaFormat.KEY_CHANNEL_COUNT),
            encoding = format.getInteger(MediaFormat.KEY_PCM_ENCODING, AudioFormat.ENCODING_PCM_16BIT),
        )
        resampler = StereoResampler(
            sourceRate = format.getInteger(MediaFormat.KEY_SAMPLE_RATE),
            targetRate = targetRate,
        )
    }

    private fun emit(buffer: ByteBuffer, info: MediaCodec.BufferInfo) {
        buffer.limit(info.offset + info.size)
        buffer.position(info.offset)
        val stereo = resampler.process(samples.toStereo(buffer))
        if (stereo.isNotEmpty()) onChunk(stereo)
    }

    private companion object {
        const val TIMEOUT_US = 10_000L
    }
}
