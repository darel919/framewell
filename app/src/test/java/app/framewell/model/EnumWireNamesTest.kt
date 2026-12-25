package app.framewell.model

import app.framewell.coreFixture
import app.framewell.engine.CoreJson
import kotlinx.serialization.KSerializer
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Test

class EnumWireNamesTest {
    private val fixture = Json.parseToJsonElement(coreFixture("enums.json")).jsonObject

    @Test
    fun blendModeWireNamesMatchTheSharedFixture() {
        assertEquals(fixtureNames("BlendMode"), wireNames(BlendMode.serializer(), BlendMode.entries))
    }

    @Test
    fun transitionKindWireNamesMatchTheSharedFixture() {
        assertEquals(
            fixtureNames("TransitionKind"),
            wireNames(TransitionKind.serializer(), TransitionKind.entries),
        )
    }

    private fun fixtureNames(enumName: String): List<String> =
        fixture.getValue(enumName).jsonArray.map { it.jsonPrimitive.content }

    private fun <T> wireNames(serializer: KSerializer<T>, values: List<T>): List<String> =
        values.map { CoreJson.format.encodeToJsonElement(serializer, it).jsonPrimitive.content }
}
