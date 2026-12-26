package app.framewell.render.audio

import androidx.media3.common.C
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.transformer.EditedMediaItemSequence
import app.framewell.model.Track
import app.framewell.render.RenderContext
import app.framewell.render.audio.ducking.DuckingCurves
import app.framewell.render.audio.ducking.DuckingGain
import app.framewell.render.timeline.ClipSegment
import app.framewell.render.timeline.GapSegment
import app.framewell.render.timeline.GeneratorSegment
import app.framewell.render.timeline.MediaItemFactory
import app.framewell.render.timeline.Segment
import app.framewell.render.timeline.TitleSegment
import app.framewell.render.timeline.TrackSegmenter
import app.framewell.render.timeline.TrackSelection
import java.util.concurrent.CompletableFuture

internal class AudioSequenceBuilder(
    private val segmenter: TrackSegmenter,
    private val items: MediaItemFactory,
    private val ducking: DuckingCurves,
    private val render: RenderContext,
) {
    fun build(track: Track): EditedMediaItemSequence {
        val builder = EditedMediaItemSequence.Builder(setOf(C.TRACK_TYPE_AUDIO))
        val curve = curveFor(track)
        for (segment in segmenter.segments(track)) {
            addSegment(builder, track, curve, segment)
        }
        return builder.build()
    }

    private fun addSegment(
        builder: EditedMediaItemSequence.Builder,
        track: Track,
        curve: CompletableFuture<FloatArray>?,
        segment: Segment,
    ) {
        when (segment) {
            is ClipSegment -> if (TrackSelection.playsSound(segment.clip, segment.media)) {
                builder.addItem(items.audioItem(segment, listOf(processorFor(track, curve, segment))))
            } else {
                builder.addGap(segment.durationUs)
            }
            is GapSegment, is TitleSegment, is GeneratorSegment -> builder.addGap(segment.durationUs)
        }
    }

    fun curveFor(track: Track): CompletableFuture<FloatArray>? = ducking.gainsFor(render, track)

    fun processorFor(track: Track, curve: CompletableFuture<FloatArray>?, segment: ClipSegment): AudioProcessor =
        ClipAudioProcessor(
            silenced = TrackSelection.isSilenced(render.project, track),
            effects = segment.clip.audioEffects + track.effects,
            shaping = AudioShaping.of(track, segment),
            ducking = curve?.let { DuckingGain(it, segment.startUs, render.options.awaitDucking) },
        )
}
