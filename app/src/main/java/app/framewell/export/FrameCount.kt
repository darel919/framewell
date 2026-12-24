package app.framewell.export

import android.media.MediaExtractor
import android.media.MediaFormat
import java.io.File

private const val MICROS_PER_SECOND = 1_000_000L
private const val VIDEO_MIME_PREFIX = "video/"

internal fun expectedFrames(durationUs: Long, fps: Int): Long =
    (durationUs * fps + MICROS_PER_SECOND - 1) / MICROS_PER_SECOND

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
        val track = (0 until extractor.trackCount).first { index ->
            extractor.getTrackFormat(index).getString(MediaFormat.KEY_MIME)?.startsWith(VIDEO_MIME_PREFIX) == true
        }
        extractor.selectTrack(track)
        var frames = 0L
        while (extractor.sampleTime >= 0) {
            frames++
            extractor.advance()
        }
        return frames
    } finally {
        extractor.release()
    }
}
