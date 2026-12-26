package app.framewell.media.proxy

import android.os.ParcelFileDescriptor
import app.framewell.engine.CoreException
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.NativeMedia
import app.framewell.media.publishFrom
import app.framewell.media.writeAtomically
import java.io.File
import java.io.IOException
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

@Serializable
internal data class ProxyVerdict(
    val action: String,
    val cause: String? = null,
    val manifest: JsonElement? = null,
) {
    val usable: Boolean get() = action != ACTION_REGENERATE

    companion object {
        const val ACTION_REGENERATE = "regenerate"
    }
}

@Serializable
internal data class ParityMismatch(
    val index: Int,
    val route: String,
    val field: String,
    val expected: String,
    val observed: String,
)

internal class ProxyVerifier(private val layout: ProxyLayout) {
    private val verdicts = ConcurrentHashMap<String, ProxyVerdict>()

    suspend fun verdict(mediaId: String, fingerprint: String, source: JsonElement?): ProxyVerdict? =
        withContext(Dispatchers.IO) { reconcile(mediaId, fingerprint, source) }

    fun identity(job: ProxyJob): String = CoreJson.string(
        askCore("media", "proxyIdentity") {
            put("fingerprint", job.sourceFingerprint)
            put("source", job.sourceColour ?: JsonNull)
        },
    )

    fun probe(file: File): JsonElement = try {
        ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY).use { descriptor ->
            CoreJson.unwrap(NativeMedia.probe(descriptor.fd, 0L, file.length()))
        }
    } catch (error: IOException) {
        JsonNull
    } catch (error: CoreException) {
        JsonNull
    }

    fun publish(job: ProxyJob, candidate: File) {
        val manifest = build(candidate, probe(candidate), job.sourceFingerprint, job.sourceColour, job.durationUs)
        layout.outputFile(job.mediaId).publishFrom(candidate)
        writeManifest(job.mediaId, manifest.toString())
    }

    fun parity(job: ProxyJob, segments: List<Segment>, routes: Map<Int, Route>): List<ParityMismatch> {
        val readings = buildJsonArray {
            segments.forEach { segment ->
                add(
                    buildJsonObject {
                        put("index", segment.index)
                        put("lengthUs", segment.lengthUs)
                        put("route", routes[segment.index]?.wire ?: UNKNOWN_ROUTE)
                        put("probe", probe(layout.segmentFile(job.mediaId, segment.index)))
                    },
                )
            }
        }
        return CoreJson.format.decodeFromJsonElement(
            ListSerializer(ParityMismatch.serializer()),
            askCore("media", "proxyParity") { put("segments", readings) },
        )
    }

    private fun reconcile(mediaId: String, fingerprint: String, source: JsonElement?): ProxyVerdict? {
        val file = layout.outputFile(mediaId).takeIf { it.isFile } ?: return null
        val key = listOf(file.path, file.length(), file.lastModified(), fingerprint, source).joinToString("|")
        return verdicts.getOrPut(key) { judgeFile(mediaId, file, fingerprint, source) }
    }

    private fun judgeFile(mediaId: String, file: File, fingerprint: String, source: JsonElement?): ProxyVerdict {
        val verdict = judge(file, probe(file), readManifest(mediaId), fingerprint, source)
        verdict.manifest?.let { writeManifest(mediaId, it.toString()) }
        return verdict
    }

    private fun judge(
        file: File,
        probe: JsonElement,
        manifest: String?,
        fingerprint: String,
        source: JsonElement?,
    ): ProxyVerdict = CoreJson.format.decodeFromJsonElement(
        ProxyVerdict.serializer(),
        askCore("media", "proxyJudge") {
            put("probe", probe)
            put("fileBytes", file.length())
            put("fingerprint", fingerprint)
            put("source", source ?: JsonNull)
            put("manifest", manifest)
        },
    )

    private fun build(
        file: File,
        probe: JsonElement,
        fingerprint: String,
        source: JsonElement?,
        expectedDurationUs: Long?,
    ): JsonElement = askCore("media", "proxyBuild") {
        put("probe", probe)
        put("fileBytes", file.length())
        put("fingerprint", fingerprint)
        put("source", source ?: JsonNull)
        expectedDurationUs?.let { put("expectedDurationUs", it) }
    }

    private fun readManifest(mediaId: String): String? =
        layout.manifestFile(mediaId).takeIf { it.isFile }?.readText()

    private fun writeManifest(mediaId: String, json: String) {
        layout.manifestFile(mediaId).writeAtomically { it.writeText(json) }
    }

    private companion object {
        const val UNKNOWN_ROUTE = "unknown"
    }
}
