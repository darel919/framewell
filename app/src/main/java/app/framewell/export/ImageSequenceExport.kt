package app.framewell.export

import android.content.Context
import android.net.Uri
import android.os.SystemClock
import android.util.Log
import androidx.annotation.Keep
import app.framewell.R
import app.framewell.engine.CoreException
import app.framewell.engine.CoreJson
import app.framewell.playback.PreviewFiles
import java.io.Closeable
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.job
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.put
import org.json.JSONObject

private const val TAG = "ImageSequenceExport"
private const val CHECKPOINT_MISMATCH = "image.checkpointMismatch"

@Keep
internal class ImageSequenceCallbacks(
    context: Context,
    relativePath: String,
    private val job: Job,
    private val report: (Long, Long) -> Unit,
) : Closeable {
    private val files = PreviewFiles(context)
    private var lastProgress = 0L
    private val adapter = ImageSequenceStorage(context, relativePath)

    fun open(uri: String): LongArray = files.open(uri)

    fun progress(fraction: Float): Boolean = fraction.isFinite() && job.isActive

    fun storage(wire: String): String = try {
        val request = JSONObject(wire)
        val result = if (request.getString("op") == "frames") {
            check(job.isActive) { "Image sequence export cancelled." }
            val completed = request.getLong("completed")
            val total = request.getLong("total")
            val now = SystemClock.elapsedRealtime()
            if (completed == 0L || completed == total || now - lastProgress >= 250L) {
                report(completed, total)
                lastProgress = now
            }
            null
        } else {
            adapter.invoke(request)
        }
        JSONObject().put("data", result ?: JSONObject.NULL).toString()
    } catch (_: Exception) {
        JSONObject().put("error", "image.storageFailed").toString()
    }

    override fun close() = files.close()
}

internal class ImageSequenceExport(private val context: Context, private val job: PendingExport) {
    suspend fun run(publish: (ExportState) -> Unit): ExportState = try {
        val count = invoke(discard = false) { completed, total ->
            publish(
                ExportState.Running(
                    progress = (completed.toDouble() / total).toFloat(),
                    etaSeconds = null,
                    note = context.getString(R.string.export_image_progress, completed, total),
                    playheadUs = 0,
                    durationUs = 0,
                    previewAvailable = false,
                    imageSequence = true,
                ),
            )
        }.jsonPrimitive.long
        ExportState.Done(Uri.parse(requireNotNull(job.destination)), frameCount = count)
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (failure: Exception) {
        Log.w(TAG, "Image sequence export held", failure)
        ExportState.Paused(
            context.getString(pausedReason(failure)),
            held = true,
            imageSequence = true,
        )
    }

    private fun pausedReason(failure: Exception): Int =
        if (failure is CoreException && failure.message == CHECKPOINT_MISMATCH) {
            R.string.export_image_checkpoint_mismatch
        } else {
            R.string.export_image_paused
        }

    suspend fun discard() {
        invoke(discard = true) { _, _ -> }
    }

    private suspend fun invoke(discard: Boolean, report: (Long, Long) -> Unit) = withContext(Dispatchers.IO) {
        val destination = requireNotNull(job.destination)
        val relativePath = imageDestination(Uri.parse(destination))
        val workspace = ExportWorkspace(workspaceRoot(context), requireNotNull(job.workspaceKey))
        val request = buildJsonObject {
            put("op", if (discard) "discard" else "render")
            put("workspace", workspace.directory.absolutePath)
            put("jobId", job.jobId)
            put("destination", destination)
            put("relativePath", relativePath)
            if (!discard) {
                put("snapshot", workspace.snapshotProject.absolutePath)
                put("snapshotSha256", requireNotNull(job.snapshotSha256))
                put("sequenceId", requireNotNull(job.sequenceId))
                put("appVersion", context.packageManager.getPackageInfo(context.packageName, 0).longVersionCode.toString())
                putImageOptions(requireNotNull(job.imageDepth), job.startUs, job.endUs)
            }
        }
        ImageSequenceCallbacks(context, relativePath, currentCoroutineContext().job, report).use { callbacks ->
            CoreJson.unwrap(ExportCore.imageSequence(request.toString(), callbacks))
        }
    }
}
