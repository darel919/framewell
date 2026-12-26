package app.framewell.device

import app.framewell.model.Renderer

data class GraphicsCapabilities(
    val vulkanVersion: Reading<String>,
    val vulkanExtensions: Reading<List<String>>,
    val glesVersion: Reading<String>,
    val renderPath: Renderer,
) {
    fun lines(): List<String> = listOf(
        "Vulkan: ${vulkanVersion.describe()}",
        "Vulkan extensions: ${vulkanExtensions.describe { it.joinToString().ifEmpty { "none" } }}",
        "OpenGL ES: ${glesVersion.describe()}",
        "Render path: ${renderPath.label}",
    )
}

private val Renderer.label: String
    get() = when (this) {
        Renderer.vulkan -> "Vulkan compute"
        Renderer.openGlEs -> "GLES shaders"
        Renderer.software -> "Software (CPU)"
        Renderer.auto -> "Auto"
    }

private fun <T> Reading<T>.describe(render: (T) -> String = { it.toString() }): String = when (this) {
    is Reading.Available -> render(value)
    is Reading.Unavailable -> "unavailable ($reason)"
}
