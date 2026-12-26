package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import java.io.File
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject

internal class ExportRefused(val refusal: AdmissionRefusal) : IllegalStateException(refusal.name)

internal class ExportJobFactory(private val root: File) {
    fun create(
        projectDir: File,
        sequenceId: String,
        preset: ExportPreset,
        destination: String?,
        audioOnly: Boolean,
        videoBitrate: Int,
        range: ExportRange?,
        busy: Boolean,
    ): PendingExport {
        val projectFile = File(projectDir, PROJECT_FILE)
        val snapshotSha256 = sha256Of(projectFile)
        val admission = admitExport(
            busy = busy,
            sequenceId = sequenceId,
            snapshotSha256 = snapshotSha256,
            preset = preset.copy(videoBitrate = videoBitrate),
            audioOnly = audioOnly,
            range = range,
        )
        admission.refusal?.let { throw ExportRefused(it) }
        val key = checkNotNull(admission.workspaceKey) { "Admitted export has no workspace" }
        ProjectSnapshot.copy(ExportWorkspace(root, key), projectFile)
        return PendingExport(
            sequenceId = sequenceId,
            presetId = preset.id,
            destination = destination,
            audioOnly = audioOnly,
            videoBitrate = videoBitrate,
            workspaceKey = key,
            snapshotSha256 = snapshotSha256,
            startUs = admission.startUs,
            endUs = admission.endUs,
        )
    }
}

@Serializable
internal enum class AdmissionRefusal {
    @SerialName("busy") Busy,
    @SerialName("rangeInvalid") RangeInvalid,
    @SerialName("snapshotMissing") SnapshotMissing,
}

@Serializable
internal data class Admission(
    val refusal: AdmissionRefusal? = null,
    val workspaceKey: String? = null,
    val startUs: Long = 0L,
    val endUs: Long? = null,
)

private fun admitExport(
    busy: Boolean,
    sequenceId: String,
    snapshotSha256: String,
    preset: ExportPreset,
    audioOnly: Boolean,
    range: ExportRange?,
): Admission = CoreJson.format.decodeFromJsonElement(
    Admission.serializer(),
    askCore("export", "queueAdmit") {
        put("busy", busy)
        putJsonObject("draft") {
            put("sequenceId", sequenceId)
            put("snapshotSha256", snapshotSha256)
            putPreset(preset)
            put("audioOnly", audioOnly)
            put("startUs", range?.startUs)
            put("endUs", range?.endUs)
        }
    },
)
