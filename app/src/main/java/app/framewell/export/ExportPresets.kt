package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.builtins.nullable
import kotlinx.serialization.json.put
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.JsonNull

internal data class Candidate(val preset: ExportPreset, val output: OutputSize)

internal object ExportPresets {
    fun available(sequence: Project): List<ExportPreset> = EncoderCatalog.filterEncodable(candidates(sequence))

    fun defaultFor(sequence: Project, presets: List<ExportPreset>): ExportPreset? {
        val selected = askCore("export", "presetDefault") {
            putProject(sequence)
            put("ids", JsonArray(presets.map { JsonPrimitive(it.id) }))
        }
        if (selected is JsonNull) return null
        return presets.firstOrNull { it.id == selected.jsonPrimitive.content }
    }

    fun resolve(id: String): ExportPreset? {
        val data = askCore("export", "presetResolve") { put("id", id) }
        return CoreJson.format.decodeFromJsonElement(PresetWire.serializer().nullable, data)?.toPreset()
    }

    private fun candidates(sequence: Project): List<Candidate> {
        val data = askCore("export", "presetCatalog") {
            put("sourceWidth", sequence.width)
            put("sourceHeight", sequence.height)
        }
        return CoreJson.format.decodeFromJsonElement(ListSerializer(CandidateWire.serializer()), data)
            .map(CandidateWire::toCandidate)
    }
}

@Serializable
internal data class CandidateWire(val preset: PresetWire, val output: OutputSize) {
    fun toCandidate(): Candidate = Candidate(preset.toPreset(), output)
}
