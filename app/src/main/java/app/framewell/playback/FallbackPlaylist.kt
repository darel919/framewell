package app.framewell.playback

import android.net.Uri
import android.webkit.MimeTypeMap
import androidx.media3.common.Effect
import androidx.media3.common.MediaItem
import androidx.media3.common.MimeTypes
import androidx.media3.common.PlaybackParameters
import app.framewell.engine.askCore
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.render.RenderContext
import app.framewell.render.timeline.ClipSegment
import app.framewell.render.timeline.GapSegment
import app.framewell.render.timeline.GeneratorSegment
import app.framewell.render.timeline.Segment
import app.framewell.render.timeline.SourceSelection
import app.framewell.render.timeline.SpeedSteps
import app.framewell.render.timeline.TitleSegment
import app.framewell.render.timeline.sourceEndUs
import app.framewell.render.timeline.sourceStartUs
import app.framewell.render.visual.TitleOverlay
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.put

internal class FallbackPlaylist private constructor(
    val items: List<MediaItem>,
    val timeline: PlaybackTimeline,
    val layerUnavailableSpans: List<LayerUnavailableSpan>,
    private val effects: List<List<Effect>>,
    private val silent: BooleanArray,
) {
    fun effectsAt(index: Int): List<Effect> = effects[index]

    fun isSilentAt(index: Int): Boolean = silent[index]

    companion object {
        fun build(context: RenderContext, generation: Int): FallbackPlaylist {
            val plan = FallbackTimeline.segments(context)
            val entries = plan.segments.flatMap { toEntries(context, it) }
            return FallbackPlaylist(
                items = entries.map { it.item.buildUpon().setTag(generation).build() },
                timeline = PlaybackTimeline(LongArray(entries.size) { entries[it].startUs }, entries.map { it.rate }),
                layerUnavailableSpans = plan.layerUnavailableSpans,
                effects = entries.map { it.effects },
                silent = BooleanArray(entries.size) { entries[it].silent },
            )
        }

        private fun toEntries(context: RenderContext, segment: Segment): List<PlaylistEntry> = when (segment) {
            is ClipSegment -> clipEntries(context, segment)
            is TitleSegment -> listOf(titleEntry(context, segment))
            is GeneratorSegment -> listOf(
                stillEntry(
                    context.gapFiles.generator(segment.generator, context.output.width, context.output.height),
                    segment.startUs,
                    segment.durationUs,
                ),
            )
            is GapSegment -> listOf(blackEntry(context, segment.startUs, segment.durationUs))
        }

        private fun clipEntries(context: RenderContext, segment: ClipSegment): List<PlaylistEntry> {
            if (segment.media.kind == MediaKind.image) return listOf(imageEntry(context, segment, segment.media))
            val steps = SpeedSteps.of(segment.clip, segment.startUs, segment.endUs)
            if (steps.isEmpty()) return listOf(clipEntry(context, segment, playbackRate(segment.clip)))
            return steps.map { step ->
                val piece = ClipSegment(step.startUs, step.endUs, segment.clip, segment.media)
                clipEntry(context, piece, PlaybackParameters(step.speed, step.pitch))
            }
        }

        private fun clipEntry(context: RenderContext, segment: ClipSegment, rate: PlaybackParameters): PlaylistEntry {
            val clipping = MediaItem.ClippingConfiguration.Builder()
                .setStartPositionUs(segment.sourceStartUs())
                .setEndPositionUs(segment.sourceEndUs())
                .build()
            val item = MediaItem.Builder()
                .setUri(SourceSelection.uri(segment.media, context.options.useProxies))
                .setClippingConfiguration(clipping)
                .build()
            return PlaylistEntry(
                item = item,
                startUs = segment.startUs,
                rate = rate,
                silent = segment.clip.detachedAudio,
            )
        }

        private fun imageEntry(context: RenderContext, segment: ClipSegment, media: Media): PlaylistEntry {
            val mimeType = imageMimeType(media)
            if (mimeType == null) return blackEntry(context, segment.startUs, segment.durationUs)
            val uri = SourceSelection.uri(media, context.options.useProxies)
            val item = MediaItem.Builder()
                .setUri(uri)
                .setMimeType(mimeType)
                .setImageDurationMs(durationMs(segment.durationUs))
                .build()
            return PlaylistEntry(item, segment.startUs, rate = PlaybackParameters.DEFAULT)
        }

        private fun titleEntry(context: RenderContext, segment: TitleSegment): PlaylistEntry = blackEntry(
            context,
            segment.startUs,
            segment.durationUs,
            effects = listOf(TitleOverlay.effect(segment.style, context)),
        )

        private fun blackEntry(
            context: RenderContext,
            startUs: Long,
            durationUs: Long,
            effects: List<Effect> = emptyList(),
        ): PlaylistEntry = stillEntry(context.gapFiles.black(), startUs, durationUs, effects)

        private fun stillEntry(
            uri: Uri,
            startUs: Long,
            durationUs: Long,
            effects: List<Effect> = emptyList(),
        ): PlaylistEntry {
            val item = MediaItem.Builder()
                .setUri(uri)
                .setMimeType(MimeTypes.IMAGE_PNG)
                .setImageDurationMs(durationMs(durationUs))
                .build()
            return PlaylistEntry(item, startUs, rate = PlaybackParameters.DEFAULT, effects = effects)
        }

        private fun imageMimeType(media: Media): String? {
            val extension = media.name.substringAfterLast('.', "").lowercase()
            return MimeTypeMap.getSingleton().getMimeTypeFromExtension(extension)
        }

        private fun durationMs(durationUs: Long): Long = askCore("playback", "stillDurationMs") {
            put("durationUs", durationUs)
        }.jsonPrimitive.long
    }

    private class PlaylistEntry(
        val item: MediaItem,
        val startUs: Long,
        val rate: PlaybackParameters,
        val effects: List<Effect> = emptyList(),
        val silent: Boolean = false,
    )
}
