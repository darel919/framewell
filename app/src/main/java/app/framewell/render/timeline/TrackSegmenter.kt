package app.framewell.render.timeline

import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.render.RenderContext
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put

internal class TrackSegmenter(private val context: RenderContext, private val withTail: Boolean = false) {
    fun segments(track: Track): List<Segment> {
        val reply = askCore("playback", "compositeSegments") {
            put("project", modelJson(Project.serializer(), context.project))
            put("trackId", track.id)
            put("windowStartUs", context.window.startUs)
            put("windowEndUs", context.window.endUs)
            put("withTail", withTail)
        }
        return reply.jsonArray.map { rehydrate(track, it.jsonObject) }
    }

    private fun rehydrate(track: Track, segment: JsonObject): Segment {
        val startUs = segment.longField("startUs")
        val endUs = segment.longField("endUs")
        val kind = segment.stringField("kind")
        if (kind == "gap") return GapSegment(startUs, endUs, black = segment.booleanField("black"))
        val clip = track.clips[segment.intField("clipIndex")]
        return when (kind) {
            "clip" -> ClipSegment(startUs, endUs, clip, mediaOf(clip))
            "title" -> TitleSegment(startUs, endUs, clip, requireNotNull(clip.text))
            "generator" -> GeneratorSegment(startUs, endUs, clip, requireNotNull(clip.generator))
            else -> error("Unknown timeline segment kind: $kind")
        }
    }

    private fun mediaOf(clip: Clip): Media = requireNotNull(context.project.mediaById(clip.mediaId))
}
