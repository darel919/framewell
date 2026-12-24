package app.framewell.media.proxy

import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import android.media.MediaMuxer
import app.framewell.media.writeAtomically
import java.io.File
import java.nio.ByteBuffer

internal object ProxyConcatenator {
    fun concat(segments: List<SegmentFile>, output: File) {
        output.writeAtomically { temp -> mux(segments, temp) }
    }

    private fun mux(segments: List<SegmentFile>, destination: File) {
        val muxer = MediaMuxer(destination.path, MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4)
        try {
            val outputs = addTracks(muxer, segments.first().file)
            muxer.start()
            var offsetUs = 0L
            for (segment in segments) {
                SegmentCopier(muxer, segment.file, outputs, offsetUs).copy()
                offsetUs += segment.lengthUs
            }
            muxer.stop()
        } finally {
            muxer.release()
        }
    }

    private fun addTracks(muxer: MediaMuxer, first: File): Map<String, Int> =
        trackFormats(first).mapNotNull { format ->
            kindOf(format)?.let { kind -> kind to muxer.addTrack(format) }
        }.toMap()

    private fun trackFormats(file: File): List<MediaFormat> {
        val extractor = MediaExtractor()
        try {
            extractor.setDataSource(file.path)
            return List(extractor.trackCount) { extractor.getTrackFormat(it) }
        } finally {
            extractor.release()
        }
    }
}

private fun kindOf(format: MediaFormat): String? =
    format.getString(MediaFormat.KEY_MIME)?.substringBefore('/')?.takeIf { it == "video" || it == "audio" }

private class SegmentCopier(
    private val muxer: MediaMuxer,
    private val file: File,
    private val outputs: Map<String, Int>,
    private val offsetUs: Long,
) {
    private val info = MediaCodec.BufferInfo()
    private var buffer = ByteBuffer.allocate(INITIAL_CAPACITY)

    fun copy() {
        val extractor = MediaExtractor()
        try {
            extractor.setDataSource(file.path)
            val tracks = selectTracks(extractor)
            for (track in tracks.keys) extractor.selectTrack(track)
            copySamples(extractor, tracks)
        } finally {
            extractor.release()
        }
    }

    private fun selectTracks(extractor: MediaExtractor): Map<Int, Int> {
        val selected = (0 until extractor.trackCount).mapNotNull { track ->
            kindOf(extractor.getTrackFormat(track))?.let { kind -> outputs[kind]?.let { track to it } }
        }.toMap()
        check(selected.size == outputs.size) { "Proxy segment ${file.name} is missing a track" }
        return selected
    }

    private fun copySamples(extractor: MediaExtractor, tracks: Map<Int, Int>) {
        while (extractor.sampleTrackIndex >= 0) {
            tracks[extractor.sampleTrackIndex]?.let { output -> writeSample(extractor, output) }
            extractor.advance()
        }
    }

    private fun writeSample(extractor: MediaExtractor, output: Int) {
        val size = extractor.sampleSize.toInt()
        if (buffer.capacity() < size) buffer = ByteBuffer.allocate(size)
        buffer.clear()
        val read = extractor.readSampleData(buffer, 0)
        buffer.position(0)
        buffer.limit(read)
        info.set(0, read, offsetUs + extractor.sampleTime, keyFrameFlag(extractor.sampleFlags))
        muxer.writeSampleData(output, buffer, info)
    }

    private fun keyFrameFlag(sampleFlags: Int): Int =
        if ((sampleFlags and MediaExtractor.SAMPLE_FLAG_SYNC) != 0) MediaCodec.BUFFER_FLAG_KEY_FRAME else 0

    private companion object {
        const val INITIAL_CAPACITY = 1 shl 20
    }
}
