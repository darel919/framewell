package app.framewell.ui.viewer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PreviewSettingsTest {
    @Test
    fun previewRateFollowsTheTimelineUntilAPreviewRateIsChosen() {
        assertNull(PreviewSettings().previewFrameRate)
        assertEquals(25f, effectivePreviewRate(PreviewSettings(), timelineFps = 25f), 0f)
        assertEquals(15f, effectivePreviewRate(PreviewSettings(previewFrameRate = 15f), timelineFps = 25f), 0f)
    }

    @Test
    fun missingOrUnusableStoredRatesLoadAsFollowingTheTimeline() {
        assertNull(validPreviewRate(null))
        assertNull(validPreviewRate(0f))
        assertNull(validPreviewRate(-24f))
        assertNull(validPreviewRate(Float.NaN))
        assertEquals(24f, validPreviewRate(24f))
    }
}
