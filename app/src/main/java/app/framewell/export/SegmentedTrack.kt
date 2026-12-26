package app.framewell.export

import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import android.media.MediaMuxer
import java.io.Closeable
import java.io.File
import java.nio.ByteBuffer
import kotlin.math.max

private const val MIN_SAMPLE_BYTES = 1 shl 20

internal class MediaSegment(val file: File, val offsetUs: Long)

internal class SegmentedTrack(private val segments: List<MediaSegment>, private val mimePrefix: String) {
    private var nextSegment = 0
    private var cursor: SampleCursor? = null
    private var configuration: List<ByteBuffer?>? = null

    fun format(): MediaFormat? {
        val first = segments.firstOrNull() ?: return null
        val extractor = MediaExtractor()
        return try {
            extractor.setDataSource(first.file.path)
            trackOf(extractor)?.let { track -> extractor.getTrackFormat(track) }
        } finally {
            extractor.release()
        }
    }

    fun current(): SampleCursor? {
        val active = cursor
        if (active != null && active.hasSample()) return active
        active?.close()
        cursor = null
        val next = openNextSegment() ?: return null
        cursor = next
        return current()
    }

    private fun openNextSegment(): SampleCursor? {
        if (nextSegment >= segments.size) return null
        return open(segments[nextSegment++])
    }

    private fun open(segment: MediaSegment): SampleCursor {
        val extractor = MediaExtractor()
        try {
            extractor.setDataSource(segment.file.path)
            val track = checkNotNull(trackOf(extractor)) { "${segment.file.name} has no $mimePrefix track" }
            extractor.selectTrack(track)
            val next = SampleCursor(extractor, track, segment.offsetUs)
            val format = (0..2).map { index -> next.format.getByteBuffer("csd-$index") }
            check(configuration == null || configuration == format) { "Codec configuration changed between segments." }
            configuration = format
            return next
        } catch (failure: Exception) {
            extractor.release()
            throw failure
        }
    }

    private fun trackOf(extractor: MediaExtractor): Int? = extractor.trackOfMime(mimePrefix)
}

internal class SampleCursor(
    private val extractor: MediaExtractor,
    track: Int,
    private val offsetUs: Long,
) : Closeable {
    val format: MediaFormat = extractor.getTrackFormat(track)
    private val buffer: ByteBuffer = ByteBuffer.allocateDirect(
        max(MIN_SAMPLE_BYTES, format.getInteger(MediaFormat.KEY_MAX_INPUT_SIZE, 0)),
    )
    private val originUs: Long = extractor.sampleTime

    fun hasSample(): Boolean = extractor.sampleTrackIndex >= 0

    fun timeUs(): Long = offsetUs + max(0L, extractor.sampleTime - originUs)

    fun writeTo(muxer: MediaMuxer, muxTrack: Int) {
        val time = timeUs()
        buffer.clear()
        val size = extractor.readSampleData(buffer, 0)
        check(size >= 0) { "Sample read failed at ${time}us" }
        val info = MediaCodec.BufferInfo().apply { set(0, size, time, syncFlag(extractor.sampleFlags)) }
        muxer.writeSampleData(muxTrack, buffer, info)
        extractor.advance()
    }

    override fun close() {
        extractor.release()
    }

    private fun syncFlag(sampleFlags: Int): Int =
        if ((sampleFlags and MediaExtractor.SAMPLE_FLAG_SYNC) != 0) MediaCodec.BUFFER_FLAG_KEY_FRAME else 0
}
