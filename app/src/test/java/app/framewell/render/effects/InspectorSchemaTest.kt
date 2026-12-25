package app.framewell.render.effects

import app.framewell.render.effects.builtin.BuiltInEffects
import app.framewell.render.effects.builtin.geometryEffect
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class InspectorSchemaTest {
    private val halo = EffectDescription(
        id = "test.halo",
        version = 1,
        slot = StageSlot.Grade,
        alpha = AlphaConvention.clipStage,
        needsBackdrop = false,
        needsSecondInput = false,
        parameters = listOf(EffectParameter("radius", "Radius", 0f..10f, 0.5f, 2f, keyframeable = true)),
    )

    @Test
    fun aNewEffectAppearsInTheSchemaAfterOneRegistration() {
        val registry = BuiltInEffects.registry()
        registry.register(halo)
        assertEquals(
            listOf(ControlSpec("radius", "Radius", 0f..10f, 0.5f, keyframeable = true)),
            inspectorSchema(registry)["test.halo"],
        )
    }

    @Test
    fun geometryControlsCarryTheirKeyframeFlag() {
        val controls = inspectorSchema(geometryEffect)
        assertEquals(8, controls.size)
        assertTrue(controls.all { it.keyframeable })
    }
}
