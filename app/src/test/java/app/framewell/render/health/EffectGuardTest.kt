package app.framewell.render.health

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class EffectGuardTest {
    @Test
    fun successfulStageReturnsItsValueAndRecordsNothing() {
        val health = EffectHealth()

        assertEquals(42, guardEffect(health, "clip-1", "clipVisual") { 42 })
        assertTrue(health.faults().isEmpty())
    }

    @Test
    fun failingStageIsRecordedOnceAndSkippedAfterwards() {
        val health = EffectHealth()
        var attempts = 0
        val failingBuild: () -> Int = {
            attempts++
            throw IllegalStateException("Shader failed to compile")
        }

        assertNull(guardEffect(health, "clip-1", "clipVisual", failingBuild))
        assertNull(guardEffect(health, "clip-1", "clipVisual", failingBuild))

        assertEquals(1, attempts)
        assertEquals(listOf(EffectFault("clip-1", "clipVisual", "Shader failed to compile")), health.faults())
        assertTrue(health.isDisabled("clip-1", "clipVisual"))
        assertFalse(health.isDisabled("clip-2", "clipVisual"))
    }
}
