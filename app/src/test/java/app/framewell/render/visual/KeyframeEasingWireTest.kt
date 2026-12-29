package app.framewell.render.visual

import app.framewell.engine.CoreJson
import app.framewell.model.Keyframe
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class KeyframeEasingWireTest {
    @Test
    fun holdKeyReachesCoreAsHoldAndBezierKeyOmitsTheField() {
        val hold = keyJson(Keyframe(timeUs = 0L, value = 10f, outEasing = "hold"))
        val bezier = keyJson(Keyframe(timeUs = 1_000L, value = 50f))

        assertEquals("hold", hold.getValue("outEasing").jsonPrimitive.content)
        assertFalse(bezier.containsKey("outEasing"))
    }

    private fun keyJson(key: Keyframe) =
        CoreJson.format.encodeToJsonElement(Keyframe.serializer(), key).jsonObject
}
