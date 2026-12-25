package app.framewell.render.effects

import app.framewell.render.effects.builtin.BuiltInEffects
import app.framewell.render.effects.builtin.geometryEffect
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class EffectContractTest {
    @Test
    fun everyBuiltInSatisfiesTheContract() {
        val violations = BuiltInEffects.descriptions.flatMap { it.contractViolations() }
        assertEquals(emptyList<String>(), violations)
    }

    @Test
    fun registryRejectsBlankAndDuplicateEffectIds() {
        val registry = BuiltInEffects.registry()
        assertThrows(IllegalArgumentException::class.java) { registry.register(geometryEffect) }
        assertThrows(IllegalArgumentException::class.java) { registry.register(geometryEffect.copy(id = " ")) }
    }

    @Test
    fun contractReportsBlankDuplicateAndOutOfRangeParameters() {
        val broken = geometryEffect.copy(
            parameters = listOf(
                EffectParameter(" ", "Blank", 0f..1f, 0.01f, 0.5f),
                EffectParameter("x", "Position X", -1f..1f, 0.01f, 2f),
                EffectParameter("x", "Position X again", -1f..1f, 0.01f, 0f),
            ),
        )
        val report = broken.contractViolations().joinToString("\n")
        assertTrue(report.contains("parameter id is blank"))
        assertTrue(report.contains("default is outside the range"))
        assertTrue(report.contains("duplicate parameter id"))
    }
}
