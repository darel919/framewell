package app.framewell.render.visual

import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.Track
import app.framewell.render.RenderContext
import app.framewell.render.timeline.ClipSegment
import app.framewell.render.timeline.GapSegment
import app.framewell.render.timeline.GeneratorSegment
import app.framewell.render.timeline.Segment
import app.framewell.render.timeline.TitleSegment
import app.framewell.render.timeline.TrackSegmenter

internal class PlacedAdjustment(val clip: Clip, val layer: Int)

internal class AdjustmentLayers private constructor(
    private val videoTracks: List<Track>,
    val composed: List<PlacedAdjustment>,
    private val perLayer: List<PlacedAdjustment>,
) {
    fun layerOf(track: Track): Int = videoTracks.indexOfFirst { it.id == track.id }

    fun beneath(track: Track, segment: Segment): List<PlacedAdjustment> {
        val layer = layerOf(track)
        return perLayer.filter { it.layer > layer && it.clip.startUs < segment.endUs && it.clip.endUs > segment.startUs }
    }

    companion object {
        fun plan(context: RenderContext, videoTracks: List<Track>): AdjustmentLayers {
            if (context.options.disableEffects) return AdjustmentLayers(videoTracks, emptyList(), emptyList())
            val segmenter = TrackSegmenter(context)
            val segments = videoTracks.map(segmenter::segments)
            val placed = videoTracks.withIndex().flatMap { (layer, track) ->
                track.clips.filter { it.kind == ClipKind.adjustment }.map { PlacedAdjustment(it, layer) }
            }
            val (composed, perLayer) = placed.partition { !isCoveredAbove(it, segments) }
            return AdjustmentLayers(videoTracks, composed, perLayer)
        }

        private fun isCoveredAbove(placed: PlacedAdjustment, segments: List<List<Segment>>): Boolean =
            segments.drop(placed.layer + 1).any { layer ->
                layer.any { occupies(it) && it.startUs < placed.clip.endUs && it.endUs > placed.clip.startUs }
            }

        private fun occupies(segment: Segment): Boolean = when (segment) {
            is ClipSegment, is TitleSegment, is GeneratorSegment -> true
            is GapSegment -> segment.black
        }
    }
}
