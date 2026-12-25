package app.framewell.ml

internal data class OperatorCoverage(
    val modelId: String,
    val npuOps: List<String>,
    val gpuOps: List<String>,
    val cpuOps: List<String>,
) {
    fun format(): String = listOf(
        "Model: $modelId",
        formatRoute(InferenceRoute.Npu, npuOps),
        formatRoute(InferenceRoute.Gpu, gpuOps),
        formatRoute(InferenceRoute.Cpu, cpuOps),
    ).joinToString(separator = "\n")
}

private const val NO_OPERATORS = "none"

private fun formatRoute(route: InferenceRoute, ops: List<String>): String {
    val names = ops.ifEmpty { listOf(NO_OPERATORS) }.joinToString(separator = ", ")
    return "${route.tag} (${ops.size}): $names"
}
