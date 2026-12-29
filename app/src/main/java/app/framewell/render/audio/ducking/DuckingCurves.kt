package app.framewell.render.audio.ducking

import app.framewell.device.BackgroundWork
import android.content.Context
import app.framewell.engine.CoreJson
import app.framewell.model.Ducking
import app.framewell.model.Track
import app.framewell.render.RenderContext
import app.framewell.render.renderCall
import app.framewell.render.timeline.SourceSelection
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.put

internal class DuckingCurves(private val appContext: Context) {
    private val latest = ConcurrentHashMap<String, CachedCurve>()

    fun gainsFor(render: RenderContext, track: Track): CompletableFuture<FloatArray>? {
        val ducking = track.ducking ?: return null
        val sources = sourcesOf(render, ducking.sourceTrackId)
        if (sources.isEmpty()) return null
        val key = CurveKey(ducking, sources, render.project.durationUs)
        val cached = latest[track.id]
        if (cached != null && cached.key == key && !cached.gains.isCompletedExceptionally) return cached.gains
        val gains = compute(key)
        latest[track.id] = CachedCurve(key, gains)
        return gains
    }

    private fun compute(key: CurveKey): CompletableFuture<FloatArray> {
        val envelopes = key.sources.map { DuckingAnalysis.envelope(appContext, it.uri, it.identity) }
        return CompletableFuture.allOf(*envelopes.toTypedArray()).thenApplyAsync({ _ ->
            runBlocking { BackgroundWork.checkpoint(appContext) }
            DuckingNative.gains(key.sources, envelopes.map { it.join() }, key.durationUs, key.ducking)
        }, DuckingAnalysis.executor)
    }

    private fun sourcesOf(render: RenderContext, sourceTrackId: String): List<TimedSource> {
        val reply = renderCall("duckingSources", render.project) { put("sourceTrackId", sourceTrackId) }
        return CoreJson.format.decodeFromJsonElement(ListSerializer(SourceReply.serializer()), reply)
            .mapNotNull { source ->
                val media = render.project.mediaById(source.mediaId) ?: return@mapNotNull null
                TimedSource(
                    uri = SourceSelection.uri(media, render.options.useProxies).toString(),
                    identity = source.identity,
                    startUs = source.startUs,
                    endUs = source.endUs,
                    sourceInUs = source.sourceInUs,
                    speed = source.speed,
                    speedKeys = source.speedKeys,
                )
            }
    }

    private data class CurveKey(val ducking: Ducking, val sources: List<TimedSource>, val durationUs: Long)

    private class CachedCurve(val key: CurveKey, val gains: CompletableFuture<FloatArray>)
}

@Serializable
private data class SourceReply(
    val mediaId: String,
    val identity: String,
    val startUs: Long,
    val endUs: Long,
    val sourceInUs: Long,
    val speed: Float,
    val speedKeys: JsonArray? = null,
)
