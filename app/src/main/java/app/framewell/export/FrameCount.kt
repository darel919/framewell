package app.framewell.export

import android.media.MediaExtractor
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Rate
import java.io.File
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.put

private const val VIDEO_MIME_PREFIX = "video/"

internal fun expectedFrames(durationUs: Long, rate: Rate): Long =
    askCore("export", "expectedFrames") {
        put("durationUs", durationUs)
        put("rate", CoreJson.format.encodeToJsonElement(Rate.serializer(), rate))
    }.jsonPrimitive.long

internal fun requireEveryFrame(video: File, expected: Long) {
    val found = countVideoFrames(video)
    val matches = askCore("export", "frameCountMatches") {
        put("found", found)
        put("expected", expected)
    }.jsonPrimitive.boolean
    check(matches) {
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
