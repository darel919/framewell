package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.media.writeAtomically
import java.io.File
import kotlinx.serialization.SerializationException
import kotlinx.serialization.Serializable

@Serializable
internal data class FileRecord(val bytes: Long, val sha256: String)

@Serializable
internal data class ExportManifest(
    val key: String,
    val sources: String = "",
    val chunks: Map<Int, FileRecord> = emptyMap(),
    val audio: FileRecord? = null,
)

internal class CheckpointStore(private val workspace: ExportWorkspace, private val sources: String = "") {
    private var manifest: ExportManifest = load()

    fun hasChunk(index: Int): Boolean =
        manifest.chunks[index]?.let { record -> matches(workspace.chunk(index), record) } ?: false

    fun hasAudio(): Boolean = manifest.audio?.let { record -> matches(workspace.audio, record) } ?: false

    fun recordChunk(index: Int) {
        manifest = manifest.copy(chunks = manifest.chunks + (index to recordOf(workspace.chunk(index))))
        save()
    }

    fun recordAudio() {
        manifest = manifest.copy(audio = recordOf(workspace.audio))
        save()
    }

    private fun matches(file: File, record: FileRecord): Boolean =
        file.isFile && file.length() == record.bytes && sha256Of(file) == record.sha256

    private fun recordOf(file: File): FileRecord = FileRecord(file.length(), sha256Of(file))

    private fun load(): ExportManifest {
        val fresh = ExportManifest(workspace.key, sources)
        if (!workspace.manifest.isFile) return fresh
        return try {
            val stored = CoreJson.format.decodeFromString(ExportManifest.serializer(), workspace.manifest.readText())
            if (stored.key == workspace.key && stored.sources == sources) stored else fresh
        } catch (corrupt: SerializationException) {
            fresh
        }
    }

    private fun save() {
        val json = CoreJson.format.encodeToString(ExportManifest.serializer(), manifest)
        workspace.manifest.writeAtomically { temp -> temp.writeText(json) }
    }
}
