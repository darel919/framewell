package app.framewell.render

import android.content.Context
import androidx.media3.common.C
import androidx.media3.common.Effect
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.effect.FrameDropEffect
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
import app.framewell.render.timeline.TrackSegmenter
import app.framewell.render.timeline.TrackSelection
import app.framewell.render.timeline.VideoSequenceBuilder
import app.framewell.render.visual.VisualEffectsFactory

class CompositionFactory(context: Context) {
    private val appContext = context.applicationContext
    private val gapFiles = GapImageFiles(appContext)
    private val ducking = DuckingCurves(appContext)

    fun build(project: Project, options: RenderOptions): Composition {
        val context = RenderContext.of(project, options, gapFiles)
        val videoTracks = if (options.includeVideo) TrackSelection.pictureTracks(project) else emptyList()
        val textTracks = if (options.includeVideo) TrackSelection.textTracks(project) else emptyList()
        val audioTracks = if (options.includeAudio) audioSources(project, options) else emptyList()
        val visuals = VisualEffectsFactory(context, videoTracks + textTracks)
        val clocked = options.includeVideo && (videoTracks.isEmpty() || options.exportFrameRate != null)
        val clock = if (clocked) listOf(blankSequence(context)) else emptyList()
        val sequences = clock + sequencesFor(context, videoTracks, audioTracks, visuals)
        val builder = Composition.Builder(sequences.ifEmpty { listOf(blankSequence(context)) })
        val composited = videoTracks.size + clock.size > 1
        if (composited) builder.setVideoCompositorSettings(OutputSizeSettings(context.output))
        val sizing = if (composited || !options.includeVideo) emptyList() else listOf(sizeEffect(context.output))
        return builder
            .setEffects(Effects(emptyList<AudioProcessor>(), frameDrop(project, options) + sizing + visuals.compositionEffects(textTracks)))
            .build()
    }

    private fun frameDrop(project: Project, options: RenderOptions): List<Effect> {
        val target = options.previewFps?.takeIf { it < project.frameRate } ?: return emptyList()
        return listOf(FrameDropEffect.createDefaultFrameDropEffect(target.toFloat()))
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
    ): List<EditedMediaItemSequence> {
        val segmenter = TrackSegmenter(context)
        val items = MediaItemFactory(context)
        val audio = AudioSequenceBuilder(segmenter, items, ducking, context)
        val video = VideoSequenceBuilder(segmenter, items, visuals, audio.takeIf { context.options.includeAudio }, context)
        return videoTracks.asReversed().map(video::build) + audioTracks.map(audio::build)
    }

    private fun blankSequence(context: RenderContext): EditedMediaItemSequence =
        EditedMediaItemSequence.Builder(setOf(C.TRACK_TYPE_VIDEO))
            .addItem(MediaItemFactory(context).transparentItem(context.window.durationUs, emptyList<Effect>()))
            .build()
}
