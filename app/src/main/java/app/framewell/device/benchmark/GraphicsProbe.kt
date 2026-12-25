package app.framewell.device.benchmark

import android.app.ActivityManager
import android.content.Context
import android.content.pm.PackageManager
import app.framewell.device.GraphicsCapabilities
import app.framewell.device.Reading
import app.framewell.device.RenderPath

internal class GraphicsProbe(context: Context) {
    private val packages = context.packageManager
    private val activities = context.getSystemService(ActivityManager::class.java)

    fun probe(): GraphicsCapabilities {
        val gles = glesVersionReading(activities.deviceConfigurationInfo.reqGlEsVersion)
        return GraphicsCapabilities(
            vulkanVersion = vulkanVersionReading(vulkanFeatureVersion()),
            vulkanExtensions = Reading.Unavailable(EXTENSIONS_NEED_NATIVE_PROBE),
            glesVersion = gles,
            renderPath = selectRenderPath(gles),
        )
    }

    private fun vulkanFeatureVersion(): Int? = packages.systemAvailableFeatures
        .firstOrNull { it.name == PackageManager.FEATURE_VULKAN_HARDWARE_VERSION }
        ?.version

    private companion object {
        const val EXTENSIONS_NEED_NATIVE_PROBE = "extensions are only exposed to native Vulkan code"
    }
}

internal fun vulkanVersionReading(encoded: Int?): Reading<String> = when {
    encoded == null || encoded == 0 -> Reading.Unavailable("no Vulkan version reported")
    else -> Reading.Available(formatVulkanVersion(encoded))
}

internal fun glesVersionReading(encoded: Int): Reading<String> = when (encoded) {
    0 -> Reading.Unavailable("no OpenGL ES version reported")
    else -> Reading.Available(formatGlesVersion(encoded))
}

internal fun selectRenderPath(gles: Reading<String>): RenderPath = when (gles) {
    is Reading.Available -> RenderPath.Gles
    is Reading.Unavailable -> RenderPath.Fallback
}

private fun formatVulkanVersion(encoded: Int): String =
    "${encoded ushr 22}.${(encoded ushr 12) and 0x3FF}.${encoded and 0xFFF}"

private fun formatGlesVersion(encoded: Int): String = "${encoded ushr 16}.${encoded and 0xFFFF}"
