package app.framewell.ui.viewer

import app.framewell.device.Pressure
import app.framewell.device.PressureLevel
import app.framewell.device.response.policy.PressureResponseTracker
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

    @Test
    fun autoPreviewFollowsPressureStepsDownAndRestoresOnceNominal() {
        val tracker = PressureResponseTracker(historyCapacity = 16)
        val levels = listOf(
            PressureLevel.Nominal, PressureLevel.Warn, PressureLevel.Reduce, PressureLevel.Pause,
            PressureLevel.Reduce, PressureLevel.Warn, PressureLevel.Warn, PressureLevel.Warn, PressureLevel.Nominal,
        )

        val heights = levels.mapIndexed { index, level ->
            val pressure = pressureAt(level)
            tracker.record(atMs = index * 10_000L, pressure = pressure)
            previewHeightLimit(
                scale = PreviewScale.Auto,
                projectHeight = 1080,
                pressureScale = previewPressureScale(pressure, tracker.active.value),
                deviceCap = 1080,
            )
        }

        assertEquals(listOf(1080, 810, 540, 270, 540, 810, 810, 810, 1080), heights)
    }

    private fun pressureAt(level: PressureLevel): Pressure = Pressure(
        score = 0f,
        level = level,
        minutesToFailure = null,
        previewScale = when (level) {
            PressureLevel.Nominal -> 1f
            PressureLevel.Warn -> 0.75f
            PressureLevel.Reduce -> 0.5f
            PressureLevel.Pause -> 0.25f
        },
    )
}
