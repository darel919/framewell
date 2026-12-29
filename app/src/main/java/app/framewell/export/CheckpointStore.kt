package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.writeAtomically
import java.io.File
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject

internal class CheckpointStore(private val workspace: ExportWorkspace, private val sources: String = "") {
    private var manifest: String = openManifest()

    fun hasChunk(index: Int): Boolean = workspace.chunkEvidence(index).isFile && isRecorded(index, workspace.chunk(index))

    fun hasAudio(): Boolean = isRecorded(null, workspace.audio)

    fun recordChunk(index: Int) {
        writeRecord(index, workspace.chunk(index))
    }

    fun recordAudio() {
        writeRecord(null, workspace.audio)
    }

    fun ledger(): JsonElement = askCore("export", "checkpointLedger") {
        put("manifest", manifest)
    }

    fun saveLedger(ledger: JsonElement) {
        manifest = askCore("export", "checkpointSetLedger") {
            put("manifest", manifest)
            put("ledger", ledger)
        }.let(CoreJson::string)
        workspace.manifest.writeAtomically { temp -> temp.writeText(manifest) }
    }

    private fun openManifest(): String = askCore("export", "checkpointOpen") {
        put("stored", storedManifest())
        put("key", workspace.key)
        put("sources", sources)
    }.let(CoreJson::string)

    private fun storedManifest(): String? = if (workspace.manifest.isFile) workspace.manifest.readText() else null

    private fun isRecorded(chunk: Int?, file: File): Boolean = askCore("export", "checkpointHas") {
        put("manifest", manifest)
        put("chunk", chunk)
        putFile(file)
    }.jsonPrimitive.boolean

    private fun writeRecord(chunk: Int?, file: File) {
        manifest = askCore("export", "checkpointRecord") {
            put("manifest", manifest)
            put("chunk", chunk)
            putFile(file)
        }.let(CoreJson::string)
        workspace.manifest.writeAtomically { temp -> temp.writeText(manifest) }
    }

    private fun JsonObjectBuilder.putFile(file: File) {
        if (!file.isFile) {
            put("file", JsonNull)
            return
        }
        putJsonObject("file") {
            put("bytes", file.length())
            put("sha256", sha256Of(file))
        }
    }
}
