package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.nullable
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

@Serializable
data class OutputSize(val width: Int, val height: Int)

internal fun ExportPreset.outputFor(sequence: Project): OutputSize? {
    val data = askCore("export", "outputSize", geometry(sequence))
    return CoreJson.format.decodeFromJsonElement(OutputSize.serializer().nullable, data)
}

internal fun ExportPreset.heightLimit(sequence: Project): Int =
    askCore("export", "heightLimit", geometry(sequence)).jsonPrimitive.int

private fun ExportPreset.geometry(sequence: Project): JsonObjectBuilder.() -> Unit = {
    put("sourceWidth", sequence.width)
    put("sourceHeight", sequence.height)
    put("shortEdge", shortEdge)
    put("exact", exact)
    put("deliveryTarget", delivery != null)
}
