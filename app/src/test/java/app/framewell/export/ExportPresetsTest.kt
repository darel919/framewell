package app.framewell.export

import app.framewell.model.Rate
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ExportPresetsTest {
    @Test
    fun socialAndArchivePresetsStateTheResolutionAndFrameRateTheyExport() {
        DeliveryPresets.all().forEach { preset ->
            assertTrue(preset.label, preset.label.endsWith("${preset.shortEdge}p ${preset.frameRate.label} fps"))
        }
        val reels = checkNotNull(ExportPresets.resolve("instagram-reels-v1-1440p-60"))
        assertEquals(Rate.whole(60), reels.frameRate)

        val archive = checkNotNull(ExportPresets.resolve("hevc-4k-30"))
        assertEquals("HEVC 4K 30 fps", archive.label)
        assertEquals(Rate.whole(30), archive.frameRate)
    }

    @Test
    fun unknownPresetIdResolvesToNothing() {
        assertNull(ExportPresets.resolve("instagram-reels-v1-2160p-30"))
    }
}
