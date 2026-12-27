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

@StringRes
fun rendererReason(reason: String): Int = when (reason) {
    "autoSoftware" -> R.string.renderer_auto_software
    "probeCrash" -> R.string.renderer_probe_crash
    "probeDevice" -> R.string.renderer_probe_device
    "probePipeline" -> R.string.renderer_probe_pipeline
    "probeLutAtlas" -> R.string.renderer_probe_lut_atlas
    "probeDecode" -> R.string.renderer_probe_decode
    "probeMismatch" -> R.string.renderer_probe_mismatch
    "unsupportedComposition" -> R.string.renderer_unsupported_composition
    "softwareRequired" -> R.string.renderer_software_required
    else -> R.string.renderer_probe_failed
}
