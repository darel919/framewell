package app.framewell.playback

import app.framewell.render.RenderContext
import app.framewell.render.timeline.ClipSegment
import app.framewell.render.timeline.GapSegment
import app.framewell.render.timeline.GeneratorSegment
import app.framewell.render.timeline.Segment
import app.framewell.render.timeline.TitleSegment
import app.framewell.render.timeline.TrackSegmenter
import app.framewell.render.timeline.TrackSelection

internal object FallbackTimeline {
    fun segments(context: RenderContext): List<Segment> {
        val segmenter = TrackSegmenter(context)
        val layers = TrackSelection.visibleVideo(context.project).map(segmenter::segments)
        val cuts = layers.flatten().flatMap { listOf(it.startUs, it.endUs) } +
            context.window.startUs +
            context.window.endUs
        return cuts.distinct().sorted().zipWithNext { from, to -> topmost(layers, from, to) }
    }

    private fun topmost(layers: List<List<Segment>>, fromUs: Long, toUs: Long): Segment {
        val covering = layers.asReversed().firstNotNullOfOrNull { layer ->
            layer.firstOrNull { it !is GapSegment && it.startUs <= fromUs && it.endUs >= toUs }
        }
        return when (covering) {
            is ClipSegment -> covering.copy(startUs = fromUs, endUs = toUs)
            is TitleSegment -> covering.copy(startUs = fromUs, endUs = toUs)
            is GeneratorSegment -> covering.copy(startUs = fromUs, endUs = toUs)
            else -> GapSegment(fromUs, toUs, black = true)
        }
    }
}
