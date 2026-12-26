package app.framewell.export

import java.io.File

internal class ExportJobFactory(private val root: File) {
    fun create(
        projectDir: File,
        sequenceId: String,
        preset: ExportPreset,
        destination: String?,
        audioOnly: Boolean,
        videoBitrate: Int,
        range: ExportRange?,
    ): PendingExport {
        val projectFile = File(projectDir, PROJECT_FILE)
        val snapshotSha256 = sha256Of(projectFile)
        val startUs = range?.startUs ?: 0L
        val endUs = range?.endUs
        val key = exportKey(snapshotSha256, preset.copy(videoBitrate = videoBitrate), audioOnly, startUs, endUs)
        ProjectSnapshot.copy(ExportWorkspace(root, key), projectFile)
        return PendingExport(
            sequenceId = sequenceId,
            presetId = preset.id,
            destination = destination,
            audioOnly = audioOnly,
            videoBitrate = videoBitrate,
            workspaceKey = key,
            snapshotSha256 = snapshotSha256,
            startUs = startUs,
            endUs = endUs,
        )
    }
}
