package app.framewell.playback

import android.webkit.MimeTypeMap
import androidx.media3.common.Effect
import androidx.media3.common.MediaItem
import androidx.media3.common.MimeTypes
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.render.RenderContext
import app.framewell.render.timeline.ClipSegment
import app.framewell.render.timeline.GapSegment
import app.framewell.render.timeline.Segment
import app.framewell.render.timeline.SourceSelection
import app.framewell.render.timeline.TitleSegment
import app.framewell.render.timeline.sourceEndUs
import app.framewell.render.timeline.sourceStartUs
import app.framewell.render.visual.TitleOverlay

private const val MICROS_PER_MILLI = 1_000L

internal class FallbackPlaylist private constructor(
    val items: List<MediaItem>,
    private val startsUs: LongArray,
    private val speeds: FloatArray,
    private val effects: List<List<Effect>>,
    private val silent: BooleanArray,
) {
    fun indexAt(timeUs: Long): Int {
        var low = 0
        var high = startsUs.lastIndex
        while (low < high) {
            val middle = (low + high + 1) / 2
            if (startsUs[middle] <= timeUs) low = middle else high = middle - 1
        }
        return low
    }

    fun offsetMs(index: Int, timeUs: Long): Long {
        val elapsedUs = (timeUs - startsUs[index]).coerceAtLeast(0L)
        return (elapsedUs * speeds[index].toDouble() / MICROS_PER_MILLI).toLong()
    }

    fun projectUs(index: Int, positionMs: Long): Long =
        startsUs[index] + (positionMs * MICROS_PER_MILLI / speeds[index].toDouble()).toLong()

    fun speedAt(index: Int): Float = speeds[index]

    fun effectsAt(index: Int): List<Effect> = effects[index]

    fun isSilentAt(index: Int): Boolean = silent[index]

    companion object {
        fun build(context: RenderContext): FallbackPlaylist {
            val items = FallbackTimeline.segments(context).map { toItem(context, it) }
            return FallbackPlaylist(
                items = items.map { it.item },
                startsUs = LongArray(items.size) { items[it].startUs },
                speeds = FloatArray(items.size) { items[it].speed },
                effects = items.map { it.effects },
                silent = BooleanArray(items.size) { items[it].silent },
            )
        }

        private fun toItem(context: RenderContext, segment: Segment): PlaylistEntry = when (segment) {
            is ClipSegment -> clipEntry(context, segment)
            is TitleSegment -> titleEntry(context, segment)
            is GapSegment -> blackEntry(context, segment.startUs, segment.durationUs)
        }

        private fun clipEntry(context: RenderContext, segment: ClipSegment): PlaylistEntry {
            if (segment.media.kind == MediaKind.image) return imageEntry(context, segment, segment.media)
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
                speed = SourceSelection.playbackSpeed(segment.clip),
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
            return PlaylistEntry(item, segment.startUs, speed = 1f)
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
        ): PlaylistEntry {
            val item = MediaItem.Builder()
                .setUri(context.gapFiles.black())
                .setMimeType(MimeTypes.IMAGE_PNG)
                .setImageDurationMs(durationMs(durationUs))
                .build()
            return PlaylistEntry(item, startUs, speed = 1f, effects = effects)
        }

        private fun imageMimeType(media: Media): String? {
            val extension = media.name.substringAfterLast('.', "").lowercase()
            return MimeTypeMap.getSingleton().getMimeTypeFromExtension(extension)
        }

        private fun durationMs(durationUs: Long): Long = (durationUs / MICROS_PER_MILLI).coerceAtLeast(1L)
    }

    private class PlaylistEntry(
        val item: MediaItem,
        val startUs: Long,
        val speed: Float,
        val effects: List<Effect> = emptyList(),
        val silent: Boolean = false,
    )
}
