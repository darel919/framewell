package app.framewell.render.visual

import androidx.media3.common.Effect
import androidx.media3.effect.OverlayEffect
import app.framewell.model.Track
import app.framewell.render.RenderContext
import app.framewell.render.health.EffectHealth
import app.framewell.render.timeline.ClipSegment
import app.framewell.render.timeline.GapSegment
import app.framewell.render.timeline.GeneratorSegment
import app.framewell.render.timeline.Segment
import app.framewell.render.timeline.SourceSelection
import app.framewell.render.timeline.TitleSegment
import app.framewell.render.timeline.TrackSegmenter
import app.framewell.render.visual.retime.MotionRetimeEffect

internal class VisualEffectsFactory(private val context: RenderContext, visibleVideo: List<Track>, opaque: Boolean) {
    private val stages = StageSettings(context, GradeAssets(), opaque)
    private val layers = AdjustmentLayers.plan(context, visibleVideo)
    val health = EffectHealth.shared

    fun compositionEffects(textTracks: List<Track>): List<Effect> {
        val texts = textTracks.mapNotNull { track -> textEffect(track)?.let { layers.layerOf(track) to it } }
        val adjustments = layers.composed.sortedBy { it.layer }.mapIndexed { index, placed ->
            placed.layer to adjustmentEffect(placed, straightInput = index > 0)
        }
        return (texts + adjustments).sortedBy { it.first }.map { it.second }
    }

    private fun textEffect(track: Track): Effect? {
        val titles = TrackSegmenter(context).segments(track).filterIsInstance<TitleSegment>()
        return if (titles.isEmpty()) null else OverlayEffect(listOf(TimedTextOverlay(titles, context)))
    }

    fun effectsFor(track: Track, segment: Segment): List<Effect> {
        val own: List<Effect> = when (segment) {
            is ClipSegment -> clipEffects(segment)
            is GeneratorSegment -> listOf(ClipVisualEffect(stages.clip(segment.clip), health))
            is TitleSegment -> listOf(OverlayEffect(listOf(TimedTextOverlay(listOf(segment), context))))
            is GapSegment -> return emptyList()
        }
        val clipOutput = segment is ClipSegment || segment is GeneratorSegment
        return own + layers.beneath(track, segment).mapIndexed { index, placed ->
            adjustmentEffect(placed, straightInput = clipOutput || index > 0)
        }
    }

    private fun clipEffects(segment: ClipSegment): List<Effect> =
        listOfNotNull(retimeEffect(segment), ClipVisualEffect(stages.clip(segment.clip), health))

    private fun retimeEffect(segment: ClipSegment): Effect? {
        val exporting = context.options.exportFrameRate != null
        if (!exporting || !segment.clip.smoothRetime || SourceSelection.playbackSpeed(segment.clip) >= 1f) return null
        return MotionRetimeEffect(
            frameRate = context.output.frameRate,
            startUs = segment.startUs - context.window.startUs,
            endUs = segment.endUs - context.window.startUs,
        )
    }

    private fun adjustmentEffect(placed: PlacedAdjustment, straightInput: Boolean): Effect =
        ClipVisualEffect(stages.adjustment(placed.clip, straightInput), health)
}
