package app.framewell.render

import android.content.Context
import androidx.media3.common.C
import androidx.media3.common.Effect
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.effect.Presentation
import androidx.media3.transformer.Composition
import androidx.media3.transformer.Effects
import androidx.media3.transformer.EditedMediaItemSequence
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.render.audio.AudioSequenceBuilder
import app.framewell.render.audio.ducking.DuckingCurves
import app.framewell.render.timeline.GapImageFiles
import app.framewell.render.timeline.MediaItemFactory
import app.framewell.render.timeline.TailPiece
import app.framewell.render.timeline.TailSegmenter
import app.framewell.render.timeline.TailSequenceBuilder
import app.framewell.render.timeline.TrackSegmenter
import app.framewell.render.timeline.TrackSelection
import app.framewell.render.timeline.VideoSequenceBuilder
import app.framewell.render.visual.GradeUnavailable
import app.framewell.render.visual.Media3Ledger
import app.framewell.render.visual.RenderIntent
import app.framewell.render.visual.VisualEffectsFactory

class CompositionFactory(context: Context) {
    private val appContext = context.applicationContext
    private val gapFiles = GapImageFiles(appContext)
    private val ducking = DuckingCurves(appContext)

    fun build(project: Project, options: RenderOptions, previewTail: Boolean = false): Composition {
        val context = RenderContext.of(project, options, gapFiles)
        val gradeSession = if (options.intent == RenderIntent.interactive) {
            GradeUnavailable.beginMedia3Session()
        } else {
            null
        }
        if (options.includeVideo && options.intent == RenderIntent.export) Media3Ledger.plan(context)
        val videoTracks = if (options.includeVideo) TrackSelection.pictureTracks(project) else emptyList()
        val textTracks = if (options.includeVideo) TrackSelection.textTracks(project) else emptyList()
        val audioTracks = if (options.includeAudio) audioSources(project, options) else emptyList()
        val clocked = options.includeVideo && (videoTracks.isEmpty() || options.exportFrameRate != null)
        val clock = if (clocked) listOf(blankSequence(context, black = videoTracks.isEmpty())) else emptyList()
        val tails = TailSegmenter(context, previewTail).plan(videoTracks)
        val composited = videoTracks.size + clock.size + tails.size > 1
        val visuals = VisualEffectsFactory(
            context,
            appContext,
            videoTracks + textTracks,
            opaque = !composited,
            intent = options.intent,
            gradeSession = gradeSession,
        )
        val sequences = clock + sequencesFor(context, videoTracks, audioTracks, visuals, tails, previewTail)
        val builder = Composition.Builder(sequences.ifEmpty { listOf(blankSequence(context, black = false)) })
        if (composited) builder.setVideoCompositorSettings(OutputSizeSettings(context.output))
        val sizing = if (composited || !options.includeVideo) emptyList() else listOf(sizeEffect(context.output))
        return builder
            .setEffects(Effects(emptyList<AudioProcessor>(), sizing + visuals.compositionEffects(textTracks)))
            .build()
    }

    private fun sizeEffect(output: OutputFormat): Effect =
        Presentation.createForWidthAndHeight(output.width, output.height, Presentation.LAYOUT_SCALE_TO_FIT)

    private fun audioSources(project: Project, options: RenderOptions): List<Track> {
        val embedded = if (options.includeVideo) emptyList() else TrackSelection.soundingVideo(project)
        return TrackSelection.audibleAudio(project) + embedded
    }

    private fun sequencesFor(
        context: RenderContext,
        videoTracks: List<Track>,
        audioTracks: List<Track>,
        visuals: VisualEffectsFactory,
        tails: Map<String, List<TailPiece>>,
        withTail: Boolean,
    ): List<EditedMediaItemSequence> {
        val segmenter = TrackSegmenter(context, withTail)
        val items = MediaItemFactory(context)
        val audio = AudioSequenceBuilder(segmenter, items, ducking, context)
        val video = VideoSequenceBuilder(segmenter, items, visuals, audio.takeIf { context.options.includeAudio }, context)
        val tail = TailSequenceBuilder(items, visuals, context.options.intent == RenderIntent.export)
        val picture = videoTracks.asReversed().flatMap { track ->
            listOfNotNull(video.build(track), tails[track.id]?.let { tail.build(track, it) })
        }
        return picture + audioTracks.map(audio::build)
    }

    private fun blankSequence(context: RenderContext, black: Boolean): EditedMediaItemSequence {
        val items = MediaItemFactory(context)
        val duration = context.window.durationUs
        val item = if (black) items.blackItem(duration) else items.clockItem(duration)
        return EditedMediaItemSequence.Builder(setOf(C.TRACK_TYPE_VIDEO)).addItem(item).build()
    }
}
