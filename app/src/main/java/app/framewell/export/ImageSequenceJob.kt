package app.framewell.export

import android.content.Context
import android.net.Uri
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import java.io.File
import java.util.UUID
import kotlinx.serialization.json.put

internal fun createImageJob(
    context: Context,
    projectDir: File,
    sequenceId: String,
    destination: Uri,
    depth: ImageDepth,
    range: ExportRange?,
): PendingExport {
    check(!imageReleaseHeld(context)) { context.getString(R.string.export_image_release_hold) }
    imageDestination(destination)
    val source = File(projectDir, PROJECT_FILE)
    val digest = sha256Of(source)
    val jobId = UUID.randomUUID().toString()
    val key = CoreJson.string(
        askCore("export", "imageWorkspace") {
            put("jobId", jobId)
            put("snapshotSha256", digest)
            put("busy", PendingExportStore(context).load() != null)
        },
    )
    ProjectSnapshot.copy(ExportWorkspace(workspaceRoot(context), key), source)
    return PendingExport(
        jobId = jobId,
        sequenceId = sequenceId,
        presetId = "",
        destination = destination.toString(),
        audioOnly = false,
        workspaceKey = key,
        snapshotSha256 = digest,
        startUs = range?.startUs ?: 0L,
        endUs = range?.endUs,
        imageDepth = depth,
    )
}
