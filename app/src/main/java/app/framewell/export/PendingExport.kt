package app.framewell.export

import android.content.Context
import app.framewell.engine.CoreJson
import app.framewell.model.Renderer
import app.framewell.media.writeAtomically
import java.io.File
import java.util.UUID
import kotlinx.serialization.SerializationException
import kotlinx.serialization.Serializable

@Serializable
internal data class PendingExport(
    val jobId: String = UUID.randomUUID().toString(),
    val sequenceId: String? = null,
    val presetId: String,
    val hdrOverride: String? = null,
    val destination: String? = null,
    val audioOnly: Boolean,
    val workspaceKey: String? = null,
    val snapshotSha256: String? = null,
    val videoBitrate: Int? = null,
    val copyStarted: Boolean = false,
    val mediaUri: String? = null,
    val folderPublishName: String? = null,
    val waiting: List<PendingSource> = emptyList(),
    val startUs: Long = 0L,
    val endUs: Long? = null,
    val software: Boolean = false,
    val failure: ExportFailure? = null,
    val retryRenderer: Renderer? = null,
    val imageDepth: ImageDepth? = null,
    val imageHold: String? = null,
    val imageHeld: Boolean = false,
    val queueJobId: String? = null,
    val outputName: String? = null,
    val stemTrackId: String? = null,
)

@Serializable
internal data class PendingSource(val name: String, val uri: String)

internal class PendingExportStore(context: Context) {
    private val file = File(context.filesDir, "export/pending.json")

    fun load(): PendingExport? {
        if (!file.isFile) return null
        return try {
            CoreJson.format.decodeFromString(PendingExport.serializer(), file.readText())
        } catch (unreadable: SerializationException) {
            null
        }
    }

    fun save(job: PendingExport) {
        val json = CoreJson.format.encodeToString(PendingExport.serializer(), job)
        file.writeAtomically { temp -> temp.writeText(json) }
    }

    fun clear(): Boolean = !file.exists() || file.delete()
}
