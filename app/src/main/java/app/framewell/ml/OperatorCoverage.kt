package app.framewell.ml

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.builtins.serializer
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.put

internal data class OperatorCoverage(
    val modelId: String,
    val npuOps: List<String>,
    val gpuOps: List<String>,
    val cpuOps: List<String>,
) {
    fun format(): String = CoreJson.string(
        askCore("diagnostics", "operatorCoverage") {
            put("modelId", modelId)
            put("npuOps", operatorList(npuOps))
            put("gpuOps", operatorList(gpuOps))
            put("cpuOps", operatorList(cpuOps))
        },
    )
}

private fun operatorList(ops: List<String>): JsonElement =
    CoreJson.format.encodeToJsonElement(ListSerializer(String.serializer()), ops)
