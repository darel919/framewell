package app.framewell.media.proxy

import android.os.ParcelFileDescriptor
import app.framewell.engine.CoreException
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.NativeMedia
import app.framewell.media.publishFrom
import app.framewell.media.tempSibling
import app.framewell.media.writeAtomically
import java.io.File
import java.io.IOException
import java.nio.file.Files
import java.nio.file.StandardCopyOption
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
            CoreJson.unwrap(NativeMedia.probe(descriptor.fd, 0L, file.length(), -1))
        }
    } catch (error: IOException) {
        JsonNull
    } catch (error: CoreException) {
        JsonNull
    }

    fun publish(job: ProxyJob, candidate: File) {
        val manifest = build(candidate, probe(candidate), job.sourceFingerprint, job.sourceColour, job.durationUs)
        layout.commitFor(job.mediaId).publish(candidate, manifest.toString())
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
        val manifest = readManifest(mediaId)
        val key = listOf(file.path, file.length(), file.lastModified(), fingerprint, source, manifest).joinToString("|")
        return verdicts.getOrPut(key) { judgeFile(mediaId, file, manifest, fingerprint, source) }
    }

    private fun judgeFile(
        mediaId: String,
        file: File,
        manifest: String?,
        fingerprint: String,
        source: JsonElement?,
    ): ProxyVerdict {
        val verdict = judge(file, probe(file), manifest, fingerprint, source)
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

internal class ProxyCommit(private val output: File, private val manifest: File) {
    private val staged = manifest.tempSibling()
    private val previous = File("${output.path}$PREVIOUS_SUFFIX")
    private val transaction = File("${output.path}$TRANSACTION_SUFFIX")

    fun publish(candidate: File, manifestJson: String) {
        try {
            staged.writeText(manifestJson)
            val replacing = output.isFile
            if (replacing) Files.move(output.toPath(), previous.toPath(), StandardCopyOption.REPLACE_EXISTING)
            try {
                transaction.writeText(manifestJson)
                output.publishFrom(candidate)
                manifest.publishFrom(staged)
            } catch (error: IOException) {
                rollBack(replacing, error)
                throw error
            }
            Files.deleteIfExists(transaction.toPath())
            previous.delete()
        } finally {
            staged.delete()
        }
    }

    fun recover() {
        val expectedManifest = transaction.takeIf { it.isFile }?.readText()
        val committed = expectedManifest != null && output.isFile && manifest.isFile &&
            manifest.readText() == expectedManifest
        if (expectedManifest != null && !committed) {
            Files.deleteIfExists(output.toPath())
            if (previous.isFile) restorePrevious()
        } else if (expectedManifest == null && !output.isFile && previous.isFile) {
            restorePrevious()
        }
        Files.deleteIfExists(staged.toPath())
        Files.deleteIfExists(transaction.toPath())
        Files.deleteIfExists(previous.toPath())
    }

    private fun rollBack(replacing: Boolean, failure: IOException) {
        try {
            Files.deleteIfExists(output.toPath())
            if (replacing) restorePrevious()
            Files.deleteIfExists(transaction.toPath())
        } catch (rollback: IOException) {
            failure.addSuppressed(rollback)
        }
    }

    private fun restorePrevious() {
        Files.move(
            previous.toPath(),
            output.toPath(),
            StandardCopyOption.REPLACE_EXISTING,
            StandardCopyOption.ATOMIC_MOVE,
        )
    }

    private companion object {
        const val PREVIOUS_SUFFIX = ".previous"
        const val TRANSACTION_SUFFIX = ".publishing"
    }
}
