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
    private data class CachedVerdict(val key: String, val verdict: ProxyVerdict)

    private val verdicts = ConcurrentHashMap<String, CachedVerdict>()

    suspend fun verdict(mediaId: String, fingerprint: String, source: JsonElement?): ProxyVerdict? =
        withContext(Dispatchers.IO) { reconcile(mediaId, fingerprint, source) }

    fun identity(job: ProxyJob, targetHeight: Int, codecConfiguration: String): String = CoreJson.string(
        askCore("media", "proxyIdentity") {
            put("fingerprint", checkpointFingerprint(job, targetHeight, codecConfiguration))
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

    fun prepare(job: ProxyJob, candidate: File, segments: List<SegmentFile>): String {
        val first = segments.firstOrNull() ?: throw IOException("The proxy has no verified segments")
        val candidateProbe = probe(candidate)
        val readings = buildJsonArray {
            add(segmentReading(0, first.lengthUs, CHECKPOINT_ROUTE, probe(first.file)))
            add(segmentReading(segments.size, job.durationUs, JOINED_ROUTE, candidateProbe))
        }
        val mismatches = mismatches(readings)
        if (mismatches.isNotEmpty()) {
            val fields = mismatches.joinToString { "${it.index} ${it.field}" }
            throw IOException("Joined proxy differs from its segments: $fields")
        }
        return build(candidate, candidateProbe, job.sourceFingerprint, job.sourceColour, job.durationUs).toString()
    }

    fun publish(mediaId: String, candidate: File, manifest: String) {
        layout.commitFor(mediaId).publish(candidate, manifest)
    }

    fun parity(job: ProxyJob, segments: List<Segment>, routes: Map<Int, Route>): List<ParityMismatch> {
        val readings = buildJsonArray {
            segments.forEach { segment ->
                val file = layout.segmentFile(job.mediaId, segment.index)
                add(
                    segmentReading(
                        segment.index,
                        segment.lengthUs,
                        routes[segment.index]?.wire ?: UNKNOWN_ROUTE,
                        probe(file),
                    ),
                )
            }
        }
        return mismatches(readings)
    }

    private fun segmentReading(
        index: Int,
        lengthUs: Long,
        route: String,
        report: JsonElement,
    ) = buildJsonObject {
        put("index", index)
        put("lengthUs", lengthUs)
        put("route", route)
        put("probe", report)
    }

    private fun mismatches(readings: JsonElement): List<ParityMismatch> = CoreJson.format.decodeFromJsonElement(
        ListSerializer(ParityMismatch.serializer()),
        askCore("media", "proxyParity") { put("segments", readings) },
    )

    private fun reconcile(mediaId: String, fingerprint: String, source: JsonElement?): ProxyVerdict? {
        val file = layout.outputFile(mediaId).takeIf { it.isFile } ?: run {
            verdicts.remove(mediaId)
            return null
        }
        val manifest = readManifest(mediaId)
        val revision = try {
            CoreJson.string(askCore("media", "proxyFileRevision") { put("path", file.path) })
        } catch (_: CoreException) {
            verdicts.remove(mediaId)
            return null
        }
        val key = listOf(file.path, revision, fingerprint, source, manifest).joinToString("|")
        verdicts[mediaId]?.takeIf { it.key == key }?.let { return it.verdict }
        val verdict = judgeFile(mediaId, file, manifest, fingerprint, source)
        verdicts[mediaId] = CachedVerdict(key, verdict)
        return verdict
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
        const val CHECKPOINT_ROUTE = "checkpoint"
        const val JOINED_ROUTE = "joined"
    }
}

internal fun checkpointFingerprint(
    job: ProxyJob,
    targetHeight: Int,
    codecConfiguration: String,
): String = buildJsonObject {
    put("revision", "proxy-checkpoint/1")
    put("sourceFingerprint", job.sourceFingerprint)
    put("sourceUri", job.sourceUri)
    put("durationUs", job.durationUs)
    put("sourceHeight", job.sourceHeight)
    put("selectedVideoTrackIndex", job.selectedVideoTrackIndex)
    put("firstVideoTrackIndex", job.firstVideoTrackIndex)
    put("frameRateBits", job.frameRate?.toBits()?.toString(16))
    put("targetHeight", targetHeight)
    put("codecConfiguration", codecConfiguration)
}.toString()

internal class ProxyCommit(private val output: File, private val manifest: File) {
    private val staged = manifest.tempSibling()
    private val previous = File("${output.path}$PREVIOUS_SUFFIX")
    private val previousManifest = File("${manifest.path}$PREVIOUS_SUFFIX")
    private val transaction = File("${output.path}$TRANSACTION_SUFFIX")

    fun publish(candidate: File, manifestJson: String) {
        try {
            staged.writeText(manifestJson)
            val hadOutput = output.isFile
            val hadManifest = manifest.isFile
            var outputMoved = false
            var manifestMoved = false
            try {
                if (hadOutput) {
                    moveToPrevious(output, previous)
                    outputMoved = true
                }
                if (hadManifest) {
                    moveToPrevious(manifest, previousManifest)
                    manifestMoved = true
                }
                transaction.writeText(manifestJson)
                output.publishFrom(candidate)
                manifest.publishFrom(staged)
            } catch (error: IOException) {
                rollBack(hadOutput, hadManifest, outputMoved, manifestMoved, error)
                throw error
            }
            Files.deleteIfExists(transaction.toPath())
            previous.delete()
            previousManifest.delete()
        } finally {
            staged.delete()
        }
    }

    fun recover() {
        val expectedManifest = transaction.takeIf { it.isFile }?.readText()
        val completePair = output.isFile && manifest.isFile
        val committed = expectedManifest != null && completePair && manifest.readText() == expectedManifest
        if (committed || (expectedManifest == null && completePair)) {
            Files.deleteIfExists(transaction.toPath())
            Files.deleteIfExists(previous.toPath())
            Files.deleteIfExists(previousManifest.toPath())
        } else if (expectedManifest != null) {
            removeFile(output)
            removeFile(manifest)
            restoreFiles()
        } else {
            restoreUnmarkedFiles()
        }
        Files.deleteIfExists(staged.toPath())
        Files.deleteIfExists(transaction.toPath())
        Files.deleteIfExists(previous.toPath())
        Files.deleteIfExists(previousManifest.toPath())
    }

    private fun rollBack(
        hadOutput: Boolean,
        hadManifest: Boolean,
        outputMoved: Boolean,
        manifestMoved: Boolean,
        failure: IOException,
    ) {
        try {
            if (outputMoved || !hadOutput) removeFile(output)
            if (manifestMoved || !hadManifest) removeFile(manifest)
            restoreFiles()
            Files.deleteIfExists(transaction.toPath())
            Files.deleteIfExists(previous.toPath())
            Files.deleteIfExists(previousManifest.toPath())
        } catch (rollback: IOException) {
            failure.addSuppressed(rollback)
        }
    }

    private fun moveToPrevious(source: File, backup: File) {
        Files.move(source.toPath(), backup.toPath(), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE)
    }

    private fun removeFile(file: File) {
        if (file.isFile) Files.deleteIfExists(file.toPath())
    }

    private fun restoreUnmarkedFiles() {
        if (previous.isFile) {
            removeFile(output)
            restoreFromBackup(previous, output)
        }
        if (previousManifest.isFile) {
            removeFile(manifest)
            restoreFromBackup(previousManifest, manifest)
        }
    }

    private fun restoreFiles() {
        if (previous.isFile) restoreFromBackup(previous, output)
        if (previousManifest.isFile) restoreFromBackup(previousManifest, manifest)
    }

    private fun restoreFromBackup(backup: File, destination: File) {
        val temporary = destination.tempSibling()
        try {
            Files.copy(backup.toPath(), temporary.toPath(), StandardCopyOption.REPLACE_EXISTING)
            Files.move(
                temporary.toPath(),
                destination.toPath(),
                StandardCopyOption.REPLACE_EXISTING,
                StandardCopyOption.ATOMIC_MOVE,
            )
        } finally {
            Files.deleteIfExists(temporary.toPath())
        }
    }

    private companion object {
        const val PREVIOUS_SUFFIX = ".previous"
        const val TRANSACTION_SUFFIX = ".publishing"
    }
}
