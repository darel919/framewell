package app.framewell.render.timeline

import androidx.media3.common.C
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.transformer.EditedMediaItemSequence
import app.framewell.model.Track
import app.framewell.render.RenderContext
import app.framewell.render.audio.AudioSequenceBuilder
import app.framewell.render.visual.VisualEffectsFactory
import java.util.concurrent.CompletableFuture

internal class VideoSequenceBuilder(
    private val segmenter: TrackSegmenter,
    private val items: MediaItemFactory,
    private val visuals: VisualEffectsFactory,
    private val audio: AudioSequenceBuilder?,
    private val render: RenderContext,
) {
    fun build(track: Track): EditedMediaItemSequence {
        val sound = audio != null && TrackSelection.hasSound(render.project, track)
        val types = if (sound) setOf(C.TRACK_TYPE_VIDEO, C.TRACK_TYPE_AUDIO) else setOf(C.TRACK_TYPE_VIDEO)
        val builder = EditedMediaItemSequence.Builder(types)
        val curve = audio?.takeIf { sound }?.curveFor(track)
        for (segment in segmenter.segments(track)) {
            addSegment(builder, track, segment) { clip -> processorsFor(track, curve, clip, sound) }
        }
        return builder.build()
    }

    private fun processorsFor(
        track: Track,
        curve: CompletableFuture<FloatArray>?,
        segment: ClipSegment,
        sound: Boolean,
    ): List<AudioProcessor>? {
        if (!sound || !TrackSelection.playsSound(segment.clip, segment.media)) return null
        return audio?.let { listOf(it.processorFor(track, curve, segment)) }
    }

    private fun addSegment(
        builder: EditedMediaItemSequence.Builder,
        track: Track,
        segment: Segment,
        processors: (ClipSegment) -> List<AudioProcessor>?,
    ) {
        when (segment) {
            is ClipSegment -> builder.addItem(items.videoItem(segment, visuals.effectsFor(track, segment), processors(segment)))
            is TitleSegment -> builder.addItem(items.transparentItem(segment.durationUs, visuals.effectsFor(track, segment)))
            is GeneratorSegment -> builder.addItem(items.generatorItem(segment, visuals.effectsFor(track, segment)))
            is GapSegment -> addGap(builder, segment)
        }
    }

    private fun addGap(builder: EditedMediaItemSequence.Builder, gap: GapSegment) {
        if (gap.black) {
            builder.addGap(gap.durationUs)
        } else {
            builder.addItem(items.transparentItem(gap.durationUs, emptyList()))
        }
    }
}
