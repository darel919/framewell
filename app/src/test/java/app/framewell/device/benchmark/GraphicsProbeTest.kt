package app.framewell.device.benchmark

import app.framewell.device.Reading
import app.framewell.device.RenderPath
import org.junit.Assert.assertEquals
import org.junit.Test

class GraphicsProbeTest {
    @Test
    fun missingReportsAreUnavailableWithReasonAndSelectTheFallbackPath() {
        assertEquals(Reading.Unavailable("no Vulkan version reported"), vulkanVersionReading(null))
        assertEquals(Reading.Unavailable("no OpenGL ES version reported"), glesVersionReading(0))
        assertEquals(RenderPath.Fallback, selectRenderPath(glesVersionReading(0)))
    }
}
