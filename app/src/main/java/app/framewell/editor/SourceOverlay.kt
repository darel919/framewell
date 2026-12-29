package app.framewell.editor

import app.framewell.engine.CoreException
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.Relinker
import app.framewell.media.SourceMonitor
import app.framewell.media.proxy.ProxyLayout
import app.framewell.media.proxy.ProxyVerdict
import app.framewell.media.proxy.ProxyVerifier
import app.framewell.media.source.EdgeHasher
import app.framewell.media.source.mediaFingerprint
import app.framewell.media.source.readSourceInfo
import app.framewell.model.MediaColour
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.model.Project
import app.framewell.ui.viewer.ProxyWarnings
import app.framewell.ui.viewer.loadProxyWarnings
import android.content.Context
import android.net.Uri
import java.io.File
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.put

internal data class SourceMeasure(val sizeBytes: Long, val modifiedMs: Long, val edgeHash: String) {
    val fingerprint: String get() = mediaFingerprint(edgeHash, modifiedMs)
}

class SourceOverlay(context: Context) {
    private val appContext = context.applicationContext
    private val proxyRoot = File(context.cacheDir, "proxies")
    private val verifier = ProxyVerifier(ProxyLayout(context.cacheDir))
    private val monitor = SourceMonitor(context)
    private val relinker = Relinker(context)
    private val mutableOffline = MutableStateFlow(emptySet<String>())
    private val reachabilityChecked = MutableStateFlow(false)
    private val requeued = ConcurrentHashMap.newKeySet<String>()

    val offline: StateFlow<Set<String>> = mutableOffline.asStateFlow()

    suspend fun watch(media: () -> List<Media>) {
        monitor.watch(media).collect { unreachable ->
            val returned = mutableOffline.value - unreachable
            val mismatched = returned.filter { id ->
                media().firstOrNull { it.id == id }?.let { !relinker.matches(it, Uri.parse(it.uri)) } ?: false
            }
            mutableOffline.value = unreachable + mismatched
            reachabilityChecked.value = true
        }
    }

    fun proxyFile(mediaId: String): File = File(File(proxyRoot, mediaId), "proxy.mp4")

    suspend fun verifiedProxies(media: List<Media>): Map<String, String> = media.mapNotNull { item ->
        if (item.selectedVideoTrackIndex == null) return@mapNotNull null
        val file = proxyFile(item.id)
        val usable = file.isFile && verifier.verdict(item.id, fingerprintOf(item), sourceOf(item))?.usable == true
        if (usable) item.id to file.path else null
    }.toMap()

    internal suspend fun proxyRevision(proxies: Map<String, String>): String = withContext(Dispatchers.IO) {
        proxies.entries.sortedBy { it.key }.joinToString(";") { (mediaId, path) ->
            val revision = try {
                CoreJson.string(askCore("media", "proxyFileRevision") { put("path", path) })
            } catch (_: CoreException) {
                "unavailable"
            }
            "$mediaId|$path|$revision"
        }
    }

    internal suspend fun proxyVerdicts(media: List<Media>): Map<String, ProxyVerdict> = media.mapNotNull { item ->
        if (item.selectedVideoTrackIndex == null) return@mapNotNull null
        if (!proxyFile(item.id).isFile) return@mapNotNull null
        verifier.verdict(item.id, fingerprintOf(item), sourceOf(item))?.let { item.id to it }
    }.toMap()

    internal suspend fun proxyWarnings(view: Project, verdicts: Map<String, ProxyVerdict>): ProxyWarnings =
        withContext(Dispatchers.IO) { loadProxyWarnings(view, verdicts) }

    internal suspend fun regenerations(media: List<Media>, verdicts: Map<String, ProxyVerdict>): List<Media> =
        withContext(Dispatchers.IO) {
            if (!reachabilityChecked.value) reachabilityChecked.first { it }
            val offline = mutableOffline.value
            val ids = regenerationIds(media, verdicts, offline)
            media.filter {
                it.id in ids && requeued.add("${it.id}|${fingerprintOf(it)}|${it.sourceRevision}|${it.colour}")
            }
        }

    private fun regenerationIds(
        media: List<Media>,
        verdicts: Map<String, ProxyVerdict>,
        offline: Set<String>,
    ): Set<String> =
        askCore("media", "proxyRequeue") {
            put("media", JsonArray(media.map { requeueCandidate(it, offline) }))
            put("verdicts", verdictsJson(verdicts))
        }.jsonArray.map { CoreJson.string(it) }.toSet()

    private fun requeueCandidate(item: Media, offline: Set<String>): JsonObject = buildJsonObject {
        put("id", item.id)
        put("kind", CoreJson.format.encodeToJsonElement(MediaKind.serializer(), item.kind))
        put("offline", item.id in offline)
    }

    private fun verdictsJson(verdicts: Map<String, ProxyVerdict>): JsonObject = buildJsonObject {
        verdicts.forEach { (mediaId, verdict) ->
            put(mediaId, CoreJson.format.encodeToJsonElement(ProxyVerdict.serializer(), verdict))
        }
    }

    internal suspend fun measuredSources(media: List<Media>): Map<String, SourceMeasure> =
        withContext(Dispatchers.IO) {
            media.filter { it.kind == MediaKind.video && !it.offline }.mapNotNull { item ->
                measure(item)?.let { item.id to it }
            }.toMap()
        }

    private fun measure(item: Media): SourceMeasure? = runCatching {
        val uri = Uri.parse(item.uri)
        val source = readSourceInfo(appContext, uri)
        if (source.virtual) {
            null
        } else {
            SourceMeasure(source.sizeBytes, source.modifiedMs, EdgeHasher.hash(appContext, uri, source.sizeBytes))
        }
    }.getOrNull()

    internal fun proxiesToReprobe(
        media: List<Media>,
        probed: Map<String, String>,
        current: Map<String, String>,
        measured: Map<String, SourceMeasure>,
    ): Set<String> = askCore("media", "proxyReprobe") {
        put("media", JsonArray(media.map { reprobeCandidate(it, probed[it.id], current[it.id], measured[it.id]) }))
    }.jsonArray.map { CoreJson.string(it) }.toSet()

    private fun reprobeCandidate(item: Media, probed: String?, current: String?, measured: SourceMeasure?): JsonObject =
        buildJsonObject {
            put("id", item.id)
            put("kind", CoreJson.format.encodeToJsonElement(MediaKind.serializer(), item.kind))
            put("offline", item.offline)
            put("probedProxy", probed)
            put("currentProxy", current)
            put("probedFingerprint", item.probedFingerprint)
            put("currentFingerprint", measured?.fingerprint)
        }

    private fun sourceOf(item: Media): JsonElement? =
        item.colour?.let { CoreJson.format.encodeToJsonElement(MediaColour.serializer(), it) }

    private fun fingerprintOf(item: Media): String = mediaFingerprint(
        item.edgeHash,
        item.modifiedMs,
        item.selectedVideoTrackIndex,
    )

    fun apply(project: Project, offlineIds: Set<String>, proxies: Map<String, String>): Project = project.copy(
        media = project.media.map { media ->
            media.copy(offline = media.id in offlineIds, proxyPath = proxies[media.id])
        },
    )
}
