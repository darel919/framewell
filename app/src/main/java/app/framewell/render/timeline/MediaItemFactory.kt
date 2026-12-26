package app.framewell.render.timeline

import android.net.Uri
import androidx.media3.common.Effect
import androidx.media3.common.MediaItem
import androidx.media3.common.MimeTypes
import androidx.media3.common.SpeedParameters
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.common.audio.SpeedProvider
import androidx.media3.transformer.Effects
import androidx.media3.transformer.EditedMediaItem
import app.framewell.engine.askCore
import app.framewell.model.MediaKind
import app.framewell.render.RenderContext
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.put

internal const val CLOCK_MEDIA_ID = "framewell-clock"

internal class MediaItemFactory(private val context: RenderContext) {
    fun videoItem(segment: ClipSegment, effects: List<Effect>, processors: List<AudioProcessor>?): EditedMediaItem =
        sourceBuilder(segment)
            .setRemoveAudio(processors == null)
            .setEffects(Effects(processors.orEmpty(), effects))
            .build()

    fun audioItem(segment: ClipSegment, processors: List<AudioProcessor>): EditedMediaItem =
        sourceBuilder(segment)
            .setRemoveVideo(true)
            .setEffects(Effects(processors, emptyList<Effect>()))
            .build()

    fun heldItem(segment: ClipSegment, frame: Uri, effects: List<Effect>): EditedMediaItem =
        stillItem(frame, segment.durationUs, effects)

    fun transparentItem(durationUs: Long, effects: List<Effect>): EditedMediaItem =
        stillItem(context.gapFiles.transparent(context.output.width, context.output.height), durationUs, effects)

    fun blackItem(durationUs: Long): EditedMediaItem =
        stillItem(context.gapFiles.black(context.output.width, context.output.height), durationUs, emptyList())

    fun clockItem(durationUs: Long): EditedMediaItem {
        val uri = context.gapFiles.transparent(context.output.width, context.output.height)
        return stillItem(uri, durationUs, emptyList(), CLOCK_MEDIA_ID)
    }

    fun generatorItem(segment: GeneratorSegment, effects: List<Effect>): EditedMediaItem =
        stillItem(context.gapFiles.generator(segment.generator, context.output.width, context.output.height), segment.durationUs, effects)

    private fun stillItem(
        uri: Uri,
        durationUs: Long,
        effects: List<Effect>,
        mediaId: String = MediaItem.DEFAULT_MEDIA_ID,
    ): EditedMediaItem =
        imageBuilder(uri, durationUs, MimeTypes.IMAGE_PNG, mediaId)
            .setRemoveAudio(true)
            .setEffects(Effects(emptyList<AudioProcessor>(), effects))
            .build()

    private fun sourceBuilder(segment: ClipSegment): EditedMediaItem.Builder {
        val uri = SourceSelection.uri(segment.media, context.options.useProxies)
        if (segment.media.kind == MediaKind.image) {
            return imageBuilder(uri, segment.durationUs, mimeType = null)
        }
        val clipping = MediaItem.ClippingConfiguration.Builder()
            .setStartPositionUs(segment.sourceStartUs())
            .setEndPositionUs(segment.sourceEndUs())
            .build()
        val mediaItem = MediaItem.Builder().setUri(uri).setClippingConfiguration(clipping).build()
        val builder = EditedMediaItem.Builder(mediaItem).setDurationUs(segment.media.durationUs)
        return withSpeed(builder, segment)
    }

    private fun imageBuilder(
        uri: Uri,
        durationUs: Long,
        mimeType: String?,
        mediaId: String = MediaItem.DEFAULT_MEDIA_ID,
    ): EditedMediaItem.Builder {
        val mediaItem = MediaItem.Builder()
            .setMediaId(mediaId)
            .setUri(uri)
            .setMimeType(mimeType)
            .setImageDurationMs(millisecondsOf(durationUs))
            .build()
        return EditedMediaItem.Builder(mediaItem)
            .setDurationUs(durationUs)
            .setFrameRate(context.output.nominalRate)
    }

    private fun withSpeed(builder: EditedMediaItem.Builder, segment: ClipSegment): EditedMediaItem.Builder {
        val clip = segment.clip
        val steps = SpeedSteps.of(clip, segment.startUs, segment.endUs)
        if (steps.isNotEmpty()) return builder.setSpeed(SpeedParameters(StepSpeed(steps), clip.preservePitch))
        if (clip.speed == 1f) return builder
        val parameters = SpeedParameters(ConstantSpeed(SourceSelection.playbackSpeed(clip)), clip.preservePitch)
        return builder.setSpeed(parameters)
    }

    private fun millisecondsOf(durationUs: Long): Long =
        askCore("render", "stillDurationMs") { put("durationUs", durationUs) }.jsonPrimitive.long
}

private class ConstantSpeed(private val speed: Float) : SpeedProvider {
    override fun getSpeed(timeUs: Long): Float = speed

    override fun getNextSpeedChangeTimeUs(timeUs: Long): Long = androidx.media3.common.C.TIME_UNSET
}

private class StepSpeed(private val steps: List<SpeedStep>) : SpeedProvider {
    private val offsets = LongArray(steps.size) { steps[it].sourceOffsetUs }

    override fun getSpeed(timeUs: Long): Float = steps.getOrNull(stepIndexAt(timeUs))?.speed ?: 1f

    override fun getNextSpeedChangeTimeUs(timeUs: Long): Long {
        val next = stepIndexAt(timeUs) + 1
        return if (next < offsets.size) offsets[next] else androidx.media3.common.C.TIME_UNSET
    }

    private fun stepIndexAt(timeUs: Long): Int {
        val found = offsets.binarySearch(timeUs)
        return if (found >= 0) found else -found - 2
    }
}
