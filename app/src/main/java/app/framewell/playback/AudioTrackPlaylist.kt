package app.framewell.playback

import androidx.media3.common.MediaItem
import androidx.media3.common.PlaybackParameters
import androidx.media3.exoplayer.source.MediaSource
import androidx.media3.exoplayer.source.SilenceMediaSource
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Track
import app.framewell.render.RenderContext
import app.framewell.render.timeline.ClipSegment
import app.framewell.render.timeline.Segment
import app.framewell.render.timeline.SourceSelection
import app.framewell.render.timeline.TrackSegmenter
import app.framewell.render.timeline.TrackSelection
import app.framewell.render.timeline.sourceEndUs
import app.framewell.render.timeline.sourceStartUs
import kotlinx.serialization.json.float
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class AudioTrackPlaylist private constructor(
    val sources: List<MediaSource>,
    val timeline: PlaybackTimeline,
    private val gains: FloatArray,
) {
    fun gainAt(index: Int): Float = gains[index]

    companion object {
        fun build(
            context: RenderContext,
            track: Track,
            sourceFactory: MediaSource.Factory,
            generation: Int,
        ): AudioTrackPlaylist {
            val entries = TrackSegmenter(context).segments(track).map { segment ->
                entryOf(context, track, segment, sourceFactory, generation)
            }
            return AudioTrackPlaylist(
                sources = entries.map { it.source },
                timeline = PlaybackTimeline(LongArray(entries.size) { entries[it].startUs }, entries.map { it.rate }),
                gains = FloatArray(entries.size) { entries[it].gain },
            )
        }

        private fun entryOf(
            context: RenderContext,
            track: Track,
            segment: Segment,
            sourceFactory: MediaSource.Factory,
            generation: Int,
        ): AudioEntry {
            if (segment is ClipSegment && TrackSelection.playsSound(segment.clip, segment.media)) {
                return clipEntry(context, track, segment, sourceFactory, generation)
            }
            return silenceEntry(segment, generation)
        }

        private fun clipEntry(
            context: RenderContext,
            track: Track,
            segment: ClipSegment,
            sourceFactory: MediaSource.Factory,
            generation: Int,
        ): AudioEntry {
            val clipping = MediaItem.ClippingConfiguration.Builder()
                .setStartPositionUs(segment.sourceStartUs())
                .setEndPositionUs(segment.sourceEndUs())
                .build()
            val item = MediaItem.Builder()
                .setUri(SourceSelection.uri(segment.media, context.options.useProxies))
                .setClippingConfiguration(clipping)
                .setTag(generation)
                .build()
            return AudioEntry(
                source = sourceFactory.createMediaSource(item),
                startUs = segment.startUs,
                rate = playbackRate(segment.clip),
                gain = attenuation(track, segment.clip),
            )
        }

        private fun silenceEntry(segment: Segment, generation: Int): AudioEntry = AudioEntry(
            source = SilenceMediaSource.Factory()
                .setDurationUs(segment.durationUs)
                .setTag(generation)
                .createMediaSource(),
            startUs = segment.startUs,
            rate = PlaybackParameters.DEFAULT,
            gain = 1f,
        )

        private fun attenuation(track: Track, clip: Clip): Float = askCore("playback", "attenuation") {
            put("clipGainDb", clip.gainDb)
            put("trackGainDb", track.gainDb)
        }.jsonPrimitive.float
    }
}

private class AudioEntry(
    val source: MediaSource,
    val startUs: Long,
    val rate: PlaybackParameters,
    val gain: Float,
)
