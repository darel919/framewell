package app.framewell.render.audio.ducking

import android.content.Context
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.Ducking
import app.framewell.model.Track
import app.framewell.model.TrackKind
import app.framewell.render.RenderContext
import app.framewell.render.timeline.SegmentClassifier
import app.framewell.render.timeline.SourceSelection
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ConcurrentHashMap

internal class DuckingCurves(private val appContext: Context) {
    private val latest = ConcurrentHashMap<String, CachedCurve>()

    fun gainsFor(render: RenderContext, track: Track): CompletableFuture<FloatArray>? {
        val ducking = track.ducking ?: return null
        val source = render.project.tracks.firstOrNull { it.id == ducking.sourceTrackId } ?: return null
        val key = CurveKey(ducking, sourcesOf(render, source), render.project.durationUs)
        val cached = latest[track.id]
        if (cached != null && cached.key == key && !cached.gains.isCompletedExceptionally) return cached.gains
        val gains = compute(key)
        latest[track.id] = CachedCurve(key, gains)
        return gains
    }

    private fun compute(key: CurveKey): CompletableFuture<FloatArray> {
        val envelopes = key.sources.map { DuckingAnalysis.envelope(appContext, it.uri, it.identity) }
        return CompletableFuture.allOf(*envelopes.toTypedArray()).thenApplyAsync({ _ ->
            val sourceDb = DuckingTimeline.sourceDb(key.sources, envelopes.map { it.join() }, key.durationUs)
            DuckingNative.gains(sourceDb, key.ducking)
        }, DuckingAnalysis.executor)
    }

    private fun sourcesOf(render: RenderContext, source: Track): List<TimedSource> =
        source.clips
            .filter { it.kind == ClipKind.media }
            .mapNotNull { timedSource(render, it) }

    private fun timedSource(render: RenderContext, clip: Clip): TimedSource? {
        val media = render.project.mediaById(clip.mediaId) ?: return null
        if (media.offline || !SegmentClassifier.carries(TrackKind.audio, media)) return null
        return TimedSource(
            uri = SourceSelection.uri(media, render.options.useProxies).toString(),
            identity = media.edgeHash,
            startUs = clip.startUs,
            endUs = clip.endUs,
            sourceInUs = clip.sourceInUs,
            speed = SourceSelection.playbackSpeed(clip),
        )
    }

    private data class CurveKey(val ducking: Ducking, val sources: List<TimedSource>, val durationUs: Long)

    private class CachedCurve(val key: CurveKey, val gains: CompletableFuture<FloatArray>)
}
