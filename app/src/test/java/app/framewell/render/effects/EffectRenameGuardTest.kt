package app.framewell.render.effects

import app.framewell.render.effects.builtin.BuiltInEffects
import org.junit.Assert.assertEquals
import org.junit.Test

class EffectRenameGuardTest {
    private val previouslyShipped = listOf(
        "geometry" to "x",
        "geometry" to "y",
        "geometry" to "scale",
        "geometry" to "rotation",
        "geometry" to "cropLeft",
        "geometry" to "cropTop",
        "geometry" to "cropRight",
        "geometry" to "cropBottom",
        "opacity" to "opacity",
        "chromaKey" to "similarity",
        "chromaKey" to "smoothness",
        "chromaKey" to "spill",
        "grade" to "saturation",
        "grade" to "hueDegrees",
        "grade" to "lightness",
        "lut" to "lutIntensity",
        "mask" to "centerX",
        "mask" to "centerY",
        "mask" to "width",
        "mask" to "height",
        "mask" to "rotation",
        "mask" to "feather",
        "grain" to "amount",
        "grain" to "size",
        "grain" to "chroma",
    )

    @Test
    fun everyPreviouslyShippedIdStillResolves() {
        val registry = BuiltInEffects.registry()
        val unresolved = previouslyShipped.filterNot { (effectId, parameterId) ->
            registry.find(effectId)?.parameters?.any { it.id == parameterId } == true
        }
        assertEquals(emptyList<Pair<String, String>>(), unresolved)
    }
}
