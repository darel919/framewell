package app.framewell.model

import app.framewell.coreFixture
import app.framewell.engine.CoreJson
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Test

class GoldenProjectTest {
    @Test
    fun goldenProjectDecodesAndEncodesWithoutDrift() {
        val fixture = coreFixture("golden_project.json")
        val project = CoreJson.format.decodeFromString(Project.serializer(), fixture)
        val encoded = CoreJson.format.encodeToJsonElement(Project.serializer(), project)
        assertEquals(Json.parseToJsonElement(fixture), encoded)
    }
}
