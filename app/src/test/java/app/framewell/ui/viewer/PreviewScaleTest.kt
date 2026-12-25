package app.framewell.ui.viewer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PreviewScaleTest {
    @Test
    fun manualFractionsHoldWhilePressureMovesAndAutoFollowsPressureBackToFull() {
        assertEquals(270, previewHeightLimit(PreviewScale.Quarter, 1080, pressureScale = 0.25f, deviceCap = null))
        assertEquals(540, previewHeightLimit(PreviewScale.Half, 1080, pressureScale = 1f, deviceCap = null))
        assertEquals(810, previewHeightLimit(PreviewScale.ThreeQuarters, 1080, pressureScale = 0.5f, deviceCap = 1080))
        assertNull(previewHeightLimit(PreviewScale.Full, 1080, pressureScale = 0.5f, deviceCap = 1080))
        assertEquals(540, previewHeightLimit(PreviewScale.Auto, 1080, pressureScale = 0.5f, deviceCap = 1080))
        assertEquals(1080, previewHeightLimit(PreviewScale.Auto, 1080, pressureScale = 1f, deviceCap = 1080))
    }

    @Test
    fun autoNeverDropsBelowAQuarterOfTheHeightEvenAtZeroPressure() {
        assertEquals(270, previewHeightLimit(PreviewScale.Auto, 1080, pressureScale = 0f, deviceCap = 1080))
    }
}
