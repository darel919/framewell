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
        return OutputTimeline(
            videoUs = videoTimes.toArray(),
            audioUs = audioTimes.toArray(),
            audioSampleRate = intOf(extractor, audio, MediaFormat.KEY_SAMPLE_RATE),
            audioChannels = intOf(extractor, audio, MediaFormat.KEY_CHANNEL_COUNT),
            raster = OutputSize(
                width = intOf(extractor, video, MediaFormat.KEY_WIDTH),
                height = intOf(extractor, video, MediaFormat.KEY_HEIGHT),
            ),
            colour = colourOf(extractor, video),
        )
    }

    private fun colourOf(extractor: MediaExtractor, track: Int?): ColourTags =
        track?.let { MediaColourTags.of(extractor.getTrackFormat(it)) } ?: ColourTags.UNTAGGED

    private fun intOf(extractor: MediaExtractor, track: Int?, key: String): Int =
        track?.let { extractor.getTrackFormat(it).getInteger(key, 0) } ?: 0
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
