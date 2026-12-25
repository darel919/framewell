package app.framewell.device

import app.framewell.device.benchmark.glesVersionReading
import app.framewell.device.benchmark.selectRenderPath
import app.framewell.device.benchmark.vulkanVersionReading
import org.junit.Assert.assertEquals
import org.junit.Test

class GraphicsCapabilitiesTest {
    @Test
    fun encodedVersionsAreShownForSettingsWithTheSelectedPath() {
        val gles = glesVersionReading(0x00030002)
        val capabilities = GraphicsCapabilities(
            vulkanVersion = vulkanVersionReading(0x401000),
            vulkanExtensions = Reading.Available(listOf("VK_KHR_swapchain", "VK_EXT_debug_utils")),
            glesVersion = gles,
            renderPath = selectRenderPath(gles),
        )
        assertEquals(
            listOf(
                "Vulkan: 1.1.0",
                "Vulkan extensions: VK_KHR_swapchain, VK_EXT_debug_utils",
                "OpenGL ES: 3.2",
                "Render path: GLES shaders",
            ),
            capabilities.lines(),
        )
    }
}
