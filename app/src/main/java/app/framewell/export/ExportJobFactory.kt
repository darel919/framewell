package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import java.io.File
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject

internal class ExportRefused(val refusal: AdmissionRefusal) : IllegalStateException(refusal.name)

internal class ExportJobFactory(
    private val root: File,
    private val snapshotDigest: (File) -> String = { file -> sha256Of(file) },
    private val admit: (ExportAdmissionRequest) -> Admission = { request -> admitExport(request) },
) {
    fun create(
        projectDir: File,
        sequenceId: String,
        preset: ExportPreset,
        destination: String?,
        audioOnly: Boolean,
        videoBitrate: Int,
        range: ExportRange?,
        busy: Boolean,
        hdrOverride: String? = null,
    ): PendingExport {
        val projectFile = File(projectDir, PROJECT_FILE)
        val snapshotSha256 = snapshotDigest(projectFile)
        val admission = admit(
            ExportAdmissionRequest(
                busy = busy,
                sequenceId = sequenceId,
                snapshotSha256 = snapshotSha256,
                preset = preset.copy(videoBitrate = videoBitrate),
                hdrOverride = hdrOverride,
                audioOnly = audioOnly,
                range = range,
            ),
        )
        admission.refusal?.let { throw ExportRefused(it) }
        val key = checkNotNull(admission.workspaceKey) { "Admitted export has no workspace" }
        ProjectSnapshot.copy(ExportWorkspace(root, key), projectFile)
        return PendingExport(
            sequenceId = sequenceId,
            presetId = preset.id,
            hdrOverride = hdrOverride,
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

internal data class ExportAdmissionRequest(
    val busy: Boolean,
    val sequenceId: String,
    val snapshotSha256: String,
    val preset: ExportPreset,
    val hdrOverride: String?,
    val audioOnly: Boolean,
    val range: ExportRange?,
)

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

private fun admitExport(request: ExportAdmissionRequest): Admission = CoreJson.format.decodeFromJsonElement(
    Admission.serializer(),
    askCore("export", "queueAdmit") {
        put("busy", request.busy)
        putJsonObject("draft") {
            put("sequenceId", request.sequenceId)
            put("snapshotSha256", request.snapshotSha256)
            putPreset(request.preset)
            put("hdrOverride", request.hdrOverride)
            put("audioOnly", request.audioOnly)
            put("startUs", request.range?.startUs)
            put("endUs", request.range?.endUs)
        }
    },
)
