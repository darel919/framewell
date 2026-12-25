package app.framewell.render.health

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class EffectGuardTest {
    @Test
    fun successfulStageReturnsItsValueAndRecordsNothing() {
        val health = EffectHealth()

        assertEquals(42, guardEffect(health, "clip-1", "clipVisual") { 42 })
        assertTrue(health.faults().isEmpty())
    }
}
