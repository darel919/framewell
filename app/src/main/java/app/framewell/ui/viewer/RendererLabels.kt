package app.framewell.ui.viewer

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.model.Renderer

@StringRes
fun rendererLabel(renderer: Renderer): Int = when (renderer) {
    Renderer.auto -> R.string.renderer_auto
    Renderer.vulkan -> R.string.renderer_vulkan
    Renderer.openGlEs -> R.string.renderer_opengl_es
    Renderer.software -> R.string.renderer_software
}

@StringRes
fun rendererDetail(renderer: Renderer): Int? = when (renderer) {
    Renderer.auto -> R.string.renderer_auto_detail
    Renderer.software -> R.string.renderer_software_detail
    Renderer.vulkan, Renderer.openGlEs -> null
}
