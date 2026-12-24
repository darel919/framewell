package app.framewell.export

import android.media.MediaExtractor
import android.media.MediaFormat
import java.io.File
import java.io.FileDescriptor

private const val VIDEO_PREFIX = "video/"
private const val AUDIO_PREFIX = "audio/"
private const val INITIAL_CAPACITY = 1024

internal object OutputProbe {
    fun ofFile(file: File): OutputTimeline = read { extractor -> extractor.setDataSource(file.path) }

    fun ofDescriptor(descriptor: FileDescriptor): OutputTimeline =
        read { extractor -> extractor.setDataSource(descriptor) }

    private fun read(open: (MediaExtractor) -> Unit): OutputTimeline {
        val extractor = MediaExtractor()
        try {
            open(extractor)
            return readSamples(extractor)
        } finally {
            extractor.release()
        }
    }

    private fun readSamples(extractor: MediaExtractor): OutputTimeline {
        val video = extractor.trackOfMime(VIDEO_PREFIX)
        val audio = extractor.trackOfMime(AUDIO_PREFIX)
        listOfNotNull(video, audio).forEach(extractor::selectTrack)
        val videoTimes = TimeList()
        val audioTimes = TimeList()
        while (extractor.sampleTrackIndex >= 0) {
            val track = extractor.sampleTrackIndex
            if (track == video) videoTimes.add(extractor.sampleTime)
            if (track == audio) audioTimes.add(extractor.sampleTime)
            extractor.advance()
        }
        return OutputTimeline(videoTimes.toArray(), audioTimes.toArray(), sampleRateOf(extractor, audio))
    }

    private fun sampleRateOf(extractor: MediaExtractor, audio: Int?): Int =
        audio?.let { extractor.getTrackFormat(it).getInteger(MediaFormat.KEY_SAMPLE_RATE, 0) } ?: 0
}

internal fun MediaExtractor.trackOfMime(prefix: String): Int? = (0 until trackCount).firstOrNull { index ->
    getTrackFormat(index).getString(MediaFormat.KEY_MIME)?.startsWith(prefix) == true
}

private class TimeList {
    private var values = LongArray(INITIAL_CAPACITY)
    private var size = 0

    fun add(timeUs: Long) {
        if (size == values.size) values = values.copyOf(size * 2)
        values[size++] = timeUs
    }

    fun toArray(): LongArray = values.copyOf(size)
}
