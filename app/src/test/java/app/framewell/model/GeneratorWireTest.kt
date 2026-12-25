package app.framewell.model

import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Test

class GeneratorWireTest {
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
    }

    @Test
    fun generatorRoundTripsWithTheCoreWireShape() {
        val solidGreen = Generator(GeneratorPattern.solid, 0xFF00FF00)
        val encoded = json.encodeToString(Generator.serializer(), solidGreen)
        assertEquals("""{"pattern":"solid","colorArgb":4278255360}""", encoded)
        assertEquals(solidGreen, json.decodeFromString(Generator.serializer(), encoded))
    }

    @Test
    fun patternNamesMatchTheCoreEnumWireNames() {
        assertEquals(
            listOf("colorBars75", "colorBars100", "grayRamp", "pluge", "solid"),
            GeneratorPattern.entries.map { it.name },
        )
    }
}
