package app.framewell.device

data class GraphicsCapabilities(
    val vulkanVersion: Reading<String>,
    val vulkanExtensions: Reading<List<String>>,
    val glesVersion: Reading<String>,
    val renderPath: RenderPath,
) {
    fun lines(): List<String> = listOf(
        "Vulkan: ${vulkanVersion.describe()}",
        "Vulkan extensions: ${vulkanExtensions.describe { it.joinToString().ifEmpty { "none" } }}",
        "OpenGL ES: ${glesVersion.describe()}",
        "Render path: ${renderPath.label}",
    )
}

enum class RenderPath(val label: String) {
    Gles("GLES shaders"),
    Fallback("Fallback (no OpenGL ES reported)"),
}

private fun <T> Reading<T>.describe(render: (T) -> String = { it.toString() }): String = when (this) {
    is Reading.Available -> render(value)
    is Reading.Unavailable -> "unavailable ($reason)"
}
