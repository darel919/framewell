package app.framewell.export

import android.content.Context
import java.io.File

internal fun workspaceRoot(context: Context): File = File(context.filesDir, "export/workspaces")

internal fun deleteWorkspaceOf(context: Context, job: PendingExport) {
    job.workspaceKey?.let { key -> ExportWorkspace(workspaceRoot(context), key).delete() }
}

internal fun removeStaleWorkspaces(context: Context, job: PendingExport) {
    val queued = runCatching { ExportQueue(context).workspaceKeys() }.getOrNull() ?: return
    val keep = queued + listOfNotNull(job.workspaceKey)
    File(context.cacheDir, "export").deleteRecursively()
    workspaceRoot(context).listFiles()
        ?.filter { directory -> directory.name !in keep }
        ?.forEach { directory -> directory.deleteRecursively() }
}

internal class ExportWorkspace(root: File, val key: String) {
    val directory = File(root, key)
    val manifest = File(directory, "checkpoints.json")
    val audio = File(directory, "audio.m4a")
    val assembled = File(directory, "assembled.mp4")
    val snapshotDirectory = File(directory, "snapshot")
    val snapshotProject = File(snapshotDirectory, PROJECT_FILE)

    val finalEvidence = File(directory, "delivery-final.json")

    fun chunkEvidence(index: Int): File = File(directory, "delivery-chunk-$index.json")

    fun chunk(index: Int): File = File(directory, "chunk-$index.mp4")

    fun delete() {
        directory.deleteRecursively()
    }
}
