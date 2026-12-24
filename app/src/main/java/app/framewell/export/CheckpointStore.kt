package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.media.writeAtomically
import kotlinx.serialization.SerializationException
import kotlinx.serialization.Serializable

@Serializable
internal data class ExportManifest(
    val key: String,
    val chunkBytes: Map<Int, Long> = emptyMap(),
    val audioBytes: Long? = null,
)

internal class CheckpointStore(private val workspace: ExportWorkspace) {
    private var manifest: ExportManifest = load()

    fun hasChunk(index: Int): Boolean {
        val recorded = manifest.chunkBytes[index] ?: return false
        return workspace.chunk(index).length() == recorded
    }

    fun hasAudio(): Boolean {
        val recorded = manifest.audioBytes ?: return false
        return workspace.audio.length() == recorded
    }

    fun recordChunk(index: Int) {
        val bytes = workspace.chunk(index).length()
        manifest = manifest.copy(chunkBytes = manifest.chunkBytes + (index to bytes))
        save()
    }

    fun recordAudio() {
        manifest = manifest.copy(audioBytes = workspace.audio.length())
        save()
    }

    private fun load(): ExportManifest {
        val fresh = ExportManifest(workspace.key)
        if (!workspace.manifest.isFile) return fresh
        return try {
            val stored = CoreJson.format.decodeFromString(ExportManifest.serializer(), workspace.manifest.readText())
            if (stored.key == workspace.key) stored else fresh
        } catch (corrupt: SerializationException) {
            fresh
        }
    }

    private fun save() {
        val json = CoreJson.format.encodeToString(ExportManifest.serializer(), manifest)
        workspace.manifest.writeAtomically { temp -> temp.writeText(json) }
    }
}
