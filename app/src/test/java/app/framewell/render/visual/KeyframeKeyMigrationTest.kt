package app.framewell.render.visual

import app.framewell.engine.CoreJson
import app.framewell.model.Clip
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class KeyframeKeyMigrationTest {
    private val shippedKeys = listOf(
        "x", "y", "scale", "rotation", "cropLeft", "cropTop", "cropRight", "cropBottom", "opacity",
    )

    @Test
    fun shippedKeysKeepTheirAnimatableOrdinalsForTheShaderBinding() {
        assertEquals(shippedKeys, Animatable.entries.map { it.key })
    }

    @Test
    fun savedClipKeyframesLoadUnderTheShippedKeys() {
        val entries = shippedKeys.joinToString(",") { "\"$it\":[{\"timeUs\":0,\"value\":0.5}]" }
        val clip = CoreJson.format.decodeFromString(Clip.serializer(), "{\"keyframes\":{$entries}}")
        assertEquals(shippedKeys.toSet(), clip.keyframes.keys)
        assertTrue(Animatable.entries.all { clip.keyframes.getValue(it.key).single().value == 0.5f })
    }
}
