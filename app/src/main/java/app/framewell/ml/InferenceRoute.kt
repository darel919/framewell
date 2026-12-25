package app.framewell.ml

import kotlinx.serialization.Serializable

@Serializable
internal enum class InferenceRoute(val tag: String, private val description: String) {
    Npu(tag = "NPU", description = "Neural processor"),
    Gpu(tag = "GPU", description = "Graphics processor"),
    Cpu(tag = "CPU", description = "Processor");

    fun label(): String = "$description ($tag)"
}
