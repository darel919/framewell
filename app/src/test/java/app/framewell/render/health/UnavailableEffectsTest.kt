package app.framewell.render.health

import app.framewell.model.Clip
import app.framewell.model.ColorGrade
import app.framewell.model.Transition
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class UnavailableEffectsTest {
    @Test
    fun activeFallbackReportsEveryEffectTheClipUses() {
        val clip = Clip(
            id = "clip-1",
            color = ColorGrade(saturation = 1.2f),
            transitionIn = Transition(durationUs = 500_000),
        )

        assertEquals(listOf("grade", "transition"), unavailableEffects(clip, fallbackActive = true))
    }

    @Test
    fun nothingIsReportedWhenFallbackIsOffOrTheClipIsPlain() {
        val graded = Clip(id = "clip-2", color = ColorGrade(saturation = 1.2f))

        assertTrue(unavailableEffects(graded, fallbackActive = false).isEmpty())
        assertTrue(unavailableEffects(Clip(id = "clip-3"), fallbackActive = true).isEmpty())
    }

    @Test
    fun adjustmentLayersAboveAddTheirEffects() {
        val plain = Clip(id = "clip-4")
        val adjustment = Clip(id = "adj-1", color = ColorGrade(saturation = 1.2f))

        assertEquals(listOf("grade"), unavailableEffects(plain, true, listOf(adjustment)))
    }
}
