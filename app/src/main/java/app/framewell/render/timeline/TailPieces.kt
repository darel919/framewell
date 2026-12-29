package app.framewell.render.timeline

import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.render.RenderContext
import app.framewell.render.visual.RenderIntent
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal sealed interface TailPiece

internal data class GapPiece(val durationUs: Long) : TailPiece

internal data class FootagePiece(val segment: ClipSegment) : TailPiece

internal data class GeneratorPiece(val segment: GeneratorSegment) : TailPiece

internal data class HeldPiece(
    val segment: ClipSegment,
    val sourceUs: Long,
    val name: String,
    val sourcePrecision: String,
    val block: String?,
    val media3Carries: Boolean,
) : TailPiece

internal class TailSegmenter(private val context: RenderContext, private val withTail: Boolean) {
    fun plan(tracks: List<Track>): Map<String, List<TailPiece>> =
        tracks.associate { it.id to pieces(it) }.filterValues { it.isNotEmpty() }

    private fun pieces(track: Track): List<TailPiece> {
        val reply = askCore("playback", "dissolveTail") {
            put("project", modelJson(Project.serializer(), context.project))
            put("trackId", track.id)
            put("windowStartUs", context.window.startUs)
            put("windowEndUs", context.window.endUs)
            put("withTail", withTail)
            put("useProxies", context.options.useProxies)
            put("exporting", context.options.intent == RenderIntent.export)
        }
        return reply.jsonArray.map { piece(track, it.jsonObject) }
    }

    private fun piece(track: Track, json: JsonObject): TailPiece {
        val startUs = json.longField("startUs")
        val endUs = json.longField("endUs")
        val kind = json.stringField("kind")
        if (kind == "gap") return GapPiece(endUs - startUs)
        val clip = track.clips[json.intField("clipIndex")]
        return when (kind) {
            "clip" -> FootagePiece(ClipSegment(startUs, endUs, clip, mediaOf(clip)))
            "generator" -> GeneratorPiece(GeneratorSegment(startUs, endUs, clip, requireNotNull(clip.generator)))
            "hold" -> HeldPiece(
                ClipSegment(startUs, endUs, clip, mediaOf(clip)),
                sourceUs = json.longField("sourceUs"),
                name = json.stringField("name"),
                sourcePrecision = json.stringField("sourcePrecision"),
                block = json["block"]?.jsonPrimitive?.contentOrNull,
                media3Carries = json.booleanField("media3Carries"),
            )
            else -> error("Unknown dissolve tail kind: $kind")
        }
    }

    private fun mediaOf(clip: Clip): Media = requireNotNull(context.project.mediaById(clip.mediaId))
}
