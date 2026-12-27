package app.framewell.render.visual

import androidx.media3.common.Effect
import androidx.media3.common.VideoFrameProcessingException
import androidx.media3.effect.OverlayEffect
import app.framewell.model.Track
import app.framewell.render.RenderContext
import app.framewell.render.timeline.ClipSegment
import app.framewell.render.timeline.GapSegment
import app.framewell.render.timeline.GeneratorSegment
import app.framewell.render.timeline.Segment
import app.framewell.render.timeline.TitleSegment
import app.framewell.render.timeline.TrackSegmenter
import app.framewell.render.visual.retime.MotionRetimeEffect

internal class VisualEffectsFactory(
    private val context: RenderContext,
    visibleVideo: List<Track>,
    opaque: Boolean,
    intent: RenderIntent = RenderIntent.interactive,
) {
    private val stages = StageSettings(context, GradeAssets(), opaque, intent)
    private val layers = AdjustmentLayers.plan(context, visibleVideo)

    fun compositionEffects(textTracks: List<Track>): List<Effect> {
        val texts = textTracks.mapNotNull { track -> textEffect(track)?.let { layers.layerOf(track) to it } }
        val adjustments = layers.composed.map { placed -> placed.layer to adjustmentEffect(placed) }
        return (texts + adjustments).sortedBy { it.first }.map { it.second }
    }

    private fun textEffect(track: Track): Effect? {
        val titles = TrackSegmenter(context).segments(track).filterIsInstance<TitleSegment>()
        return if (titles.isEmpty()) null else OverlayEffect(listOf(TimedTextOverlay(titles, context)))
    }

    fun effectsFor(track: Track, segment: Segment): List<Effect> {
        val own: List<Effect> = when (segment) {
            is ClipSegment -> clipEffects(segment)
            is GeneratorSegment -> clipPassEffects(stages.clip(segment.clip), segment.startUs)
            is TitleSegment -> listOf(OverlayEffect(listOf(TimedTextOverlay(listOf(segment), context))))
            is GapSegment -> return emptyList()
        }
        val clipOutput = segment is ClipSegment || segment is GeneratorSegment
        return own + layers.beneath(track, segment, clipOutput).map { adjustmentEffect(it) }
    }

    fun heldEffects(track: Track, segment: ClipSegment): List<Effect> =
        clipPassEffects(stages.clip(segment.clip), segment.startUs) +
            layers.beneath(track, segment, true).map { adjustmentEffect(it) }

    private fun clipEffects(segment: ClipSegment): List<Effect> {
        val settings = stages.clip(segment.clip)
        return listOfNotNull(retimeEffect(settings.plan, segment)) + clipPassEffects(settings, segment.startUs)
    }

    private fun clipPassEffects(settings: VisualSettings, startUs: Long): List<Effect> {
        if (settings.plan.effectPass) return listOf(ClipVisualEffect(settings))
        if (settings.intent == RenderIntent.export) {
            val verdict = observeMedia3(settings, FrameReport("notScheduled", emptyList(), false), startUs)
            verdict.halt?.let { throw VideoFrameProcessingException(it) }
        }
        return emptyList()
    }

    private fun retimeEffect(plan: VisualPlan, segment: ClipSegment): Effect? {
        if (!plan.retime) return null
        return MotionRetimeEffect(
            frameRate = context.output.frameRate,
            startUs = segment.startUs - context.window.startUs,
            endUs = segment.endUs - context.window.startUs,
        )
    }

    private fun adjustmentEffect(placed: PlacedAdjustment): Effect =
        ClipVisualEffect(stages.adjustment(placed.clip, placed.straightInput))
}
