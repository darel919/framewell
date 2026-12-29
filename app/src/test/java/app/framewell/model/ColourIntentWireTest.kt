package app.framewell.model

import app.framewell.engine.CoreJson
import org.junit.Assert.assertEquals
import org.junit.Test

class ColourIntentWireTest {
    @Test
    fun colourIntentWireNamesMatchTheRustSerdeNames() {
        val wireNames = mapOf(
            ColourIntent.automatic to "automatic",
            ColourIntent.rec709 to "rec709",
            ColourIntent.pq to "pq",
            ColourIntent.hlg to "hlg",
        )
        wireNames.forEach { (intent, name) ->
            val encoded = CoreJson.format.encodeToString(ColourIntent.serializer(), intent)
            assertEquals("\"$name\"", encoded)
            assertEquals(intent, CoreJson.format.decodeFromString(ColourIntent.serializer(), encoded))
        }
    }
}
