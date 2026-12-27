package app.framewell.export

import android.content.Context
import android.net.Uri
import android.util.Log
import app.framewell.FramewellApp
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.writeAtomically
import java.io.File
import java.util.UUID
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject

@Serializable
internal enum class QueueStatus {
    @SerialName("queued") Queued,
    @SerialName("running") Running,
    @SerialName("done") Done,
    @SerialName("failed") Failed,
    @SerialName("blocked") Blocked,
}

@Serializable
internal data class QueuedStem(val trackId: String, val trackName: String)

@Serializable
internal data class QueuedExport(
    val id: String,
    val outputName: String,
    val status: QueueStatus,
    val reason: String? = null,
    val sequenceId: String,
    val snapshotSha256: String,
    val presetId: String,
    val hdrOverride: String? = null,
    val videoBitrate: Int? = null,
    val audioOnly: Boolean,
    val startUs: Long = 0L,
    val endUs: Long? = null,
    val stem: QueuedStem? = null,
)

internal class QueueRequest(
    val sequenceId: String,
    val projectName: String,
    val preset: ExportPreset,
    val audioOnly: Boolean,
    val range: ExportRange?,
    val hdrOverride: String?,
    val stems: Boolean,
)

@Serializable
internal data class QueueDocument(val jobs: List<QueuedExport> = emptyList())

@Serializable
internal data class QueueReply(
    val queue: String,
    val refusal: AdmissionRefusal? = null,
    val job: QueuedExport? = null,
    val removed: List<QueuedExport> = emptyList(),
    val interrupted: List<String> = emptyList(),
    val discardsOutput: Boolean = false,
)

internal class ExportQueue(private val context: Context) {
    private val file = File(context.filesDir, FILE_PATH)
    private val root = workspaceRoot(context)

    fun refresh() {
        runCatching { synchronized(LOCK) { publish(read()) } }
            .onFailure { Log.w(TAG, "Could not read the export queue", it) }
    }

    fun enqueue(projectDir: File, request: QueueRequest): Int {
        val projectFile = File(projectDir, PROJECT_FILE)
        val targets = if (request.stems) stemsOf(projectFile, request.sequenceId) else listOf(null)
        targets.forEach { stem -> addJob(projectFile, request, stem) }
        return targets.size
    }

    fun takeNext(): PendingExport? {
        val reply = update("batchNext") {}
        return reply.job?.let { job -> start(job) }
    }

    fun settle(job: PendingExport, outcome: ExportState): ExportState {
        val terminal = terminalOf(outcome)
        val reply = update("batchFinish") {
            put("id", job.jobId)
            put("outcome", wireOf(terminal))
            put("reason", reasonOf(terminal))
        }
        if (reply.discardsOutput) discardUnpublished(job)
        if (terminal is ExportState.Done) ExportWorkspace(root, job.jobId).delete()
        return terminal
    }

    fun remove(id: String?, includeRunning: Boolean = false): List<QueuedExport> {
        val reply = update("batchRemove") {
            put("id", id)
            put("includeRunning", includeRunning)
        }
        reply.removed.forEach { ExportWorkspace(root, it.id).delete() }
        return reply.removed
    }

    fun retry(id: String) {
        update("batchRetry") { put("id", id) }
    }

    fun recover() {
        update("batchRecover") {}
        PendingExportStore(context).load()
            ?.takeIf { it.queueJobId != null }
            ?.let { PendingExportStore(context).clear() }
        refresh()
    }

    fun workspaceKeys(): Set<String> = decode(read()).map(QueuedExport::id).toSet()

    private fun addJob(projectFile: File, request: QueueRequest, stem: QueuedStem?) {
        val id = UUID.randomUUID().toString()
        val workspace = ExportWorkspace(root, id)
        ProjectSnapshot.copy(workspace, projectFile)
        val reply = try {
            update("batchAdd") {
                putJsonObject("job") {
                    put("id", id)
                    put("projectName", request.projectName)
                    put("sequenceId", request.sequenceId)
                    put("snapshotSha256", sha256Of(workspace.snapshotProject))
                    putPreset(request.preset)
                    put("hdrOverride", request.hdrOverride)
                    put("videoBitrate", request.preset.videoBitrate)
                    put("audioOnly", request.audioOnly)
                    put("startUs", request.range?.startUs)
                    put("endUs", request.range?.endUs)
                    put("stem", stemJson(stem))
                }
            }
        } catch (failure: Exception) {
            workspace.delete()
            throw failure
        }
        reply.refusal?.let { refusal ->
            workspace.delete()
            throw ExportRefused(refusal)
        }
    }

    private fun stemJson(stem: QueuedStem?) = stem?.let { CoreJson.format.encodeToJsonElement(QueuedStem.serializer(), it) } ?: JsonNull

    private fun start(job: QueuedExport): PendingExport {
        val pending = PendingExport(
            jobId = job.id,
            sequenceId = job.sequenceId,
            presetId = job.presetId,
            hdrOverride = job.hdrOverride,
            audioOnly = job.audioOnly,
            videoBitrate = job.videoBitrate,
            workspaceKey = job.id,
            snapshotSha256 = job.snapshotSha256,
            startUs = job.startUs,
            endUs = job.endUs,
            outputName = job.outputName,
            queueJobId = job.id,
            stemTrackId = job.stem?.trackId,
        )
        PendingExportStore(context).save(pending)
        (context.applicationContext as FramewellApp).diagnostics.exportStarted(job.id, job.sequenceId)
        return pending
    }

    private fun update(op: String, fields: JsonObjectBuilder.() -> Unit): QueueReply = synchronized(LOCK) {
        val before = read()
        val reply = call(before, op, fields)
        if (reply.queue != before) commit(reply.queue)
        reply
    }

    private fun call(text: String, op: String, fields: JsonObjectBuilder.() -> Unit): QueueReply =
        CoreJson.format.decodeFromJsonElement(
            QueueReply.serializer(),
            askCore("export", op) {
                put("queue", text)
                fields()
            },
        )

    private fun stemsOf(projectFile: File, sequenceId: String): List<QueuedStem> =
        CoreJson.format.decodeFromJsonElement(
            ListSerializer(QueuedStem.serializer()),
            askCore("export", "stemPlan") {
                put("path", projectFile.absolutePath)
                put("sequenceId", sequenceId)
            },
        )

    private fun terminalOf(outcome: ExportState): ExportState = when (outcome) {
        is ExportState.Done, is ExportState.Blocked, is ExportState.Failed -> outcome
        is ExportState.Paused -> ExportState.Failed(listOfNotNull(outcome.reason, outcome.failure?.detail).joinToString(". "))
        else -> ExportState.Failed(context.getString(R.string.export_queue_stopped))
    }

    private fun wireOf(state: ExportState): String = when (state) {
        is ExportState.Done -> "done"
        is ExportState.Blocked -> "blocked"
        else -> "failed"
    }

    private fun reasonOf(state: ExportState): String? = when (state) {
        is ExportState.Failed -> state.message
        is ExportState.Blocked -> state.missing.joinToString(", ")
        else -> null
    }

    private fun discardUnpublished(job: PendingExport) {
        FolderTempDocuments(context).removeForJob(job.jobId)
        runCatching { GalleryPublisher(context).discardPending(job.mediaUri?.let(Uri::parse)) }
            .onFailure { Log.w(TAG, "Could not remove the unpublished output", it) }
    }

    private fun read(): String = if (file.isFile) file.readText() else ""

    private fun commit(text: String) {
        file.writeAtomically { temp -> temp.writeText(text) }
        publish(text)
    }

    private fun publish(text: String) {
        ExportStatus.publishQueue(decode(text))
    }

    private fun decode(text: String): List<QueuedExport> =
        if (text.isBlank()) emptyList() else CoreJson.format.decodeFromString(QueueDocument.serializer(), text).jobs

    companion object {
        private val LOCK = Any()
        private const val FILE_PATH = "export/queue.json"
        private const val TAG = "ExportQueue"
    }
}
