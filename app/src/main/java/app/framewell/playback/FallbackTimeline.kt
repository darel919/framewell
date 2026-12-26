package app.framewell.playback

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.render.RenderContext
import app.framewell.render.timeline.ClipSegment
import app.framewell.render.timeline.GapSegment
import app.framewell.render.timeline.GeneratorSegment
import app.framewell.render.timeline.Segment
import app.framewell.render.timeline.TitleSegment
import app.framewell.render.timeline.booleanField
import app.framewell.render.timeline.intField
import app.framewell.render.timeline.longField
import app.framewell.render.timeline.stringField
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put

internal object FallbackTimeline {
    fun segments(context: RenderContext): List<Segment> {
        val project = context.project
        val covers = askCore("playback", "fallbackCovers") {
            put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
            put("windowStartUs", context.window.startUs)
            put("windowEndUs", context.window.endUs)
            put("withTail", true)
        }
        return covers.jsonArray.map { rehydrate(project, it.jsonObject) }
    }

    private fun rehydrate(project: Project, cover: JsonObject): Segment {
        val startUs = cover.longField("startUs")
        val endUs = cover.longField("endUs")
        val kind = cover.stringField("kind")
        if (kind == "gap") return GapSegment(startUs, endUs, black = cover.booleanField("black"))
        val clip = project.tracks[cover.intField("trackIndex")].clips[cover.intField("clipIndex")]
        return when (kind) {
            "clip" -> ClipSegment(startUs, endUs, clip, requireNotNull(project.mediaById(clip.mediaId)))
            "title" -> TitleSegment(startUs, endUs, clip, requireNotNull(clip.text))
            "generator" -> GeneratorSegment(startUs, endUs, clip, requireNotNull(clip.generator))
            else -> error("Unknown timeline segment kind: $kind")
        }
    }
}
