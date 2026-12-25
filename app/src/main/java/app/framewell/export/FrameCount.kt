package app.framewell.export

import android.media.MediaExtractor
import app.framewell.model.Rate
import java.io.File

private const val VIDEO_MIME_PREFIX = "video/"

internal fun expectedFrames(durationUs: Long, rate: Rate): Long = rate.indexAtOrAfter(durationUs)

internal fun requireEveryFrame(video: File, expected: Long) {
    val found = countVideoFrames(video)
    check(found == expected) {
        "Export stopped: $found of $expected frames were rendered. Nothing was saved."
    }
}

private fun countVideoFrames(video: File): Long {
    val extractor = MediaExtractor()
    try {
        extractor.setDataSource(video.path)
        val track = checkNotNull(extractor.trackOfMime(VIDEO_MIME_PREFIX)) { "The rendered part has no video track." }
        extractor.selectTrack(track)
        var frames = 0L
        while (extractor.sampleTrackIndex >= 0) {
            frames++
            extractor.advance()
        }
        return frames
    } finally {
        extractor.release()
    }
}
