package app.framewell.engine

import app.framewell.coreFixture
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class CommandWireTest {
    @Test
    fun everyCoreCommandDecodesAndEncodesBackUnchanged() {
        val entries = Json.parseToJsonElement(coreFixture("commands.json")).jsonArray
        assertTrue(entries.isNotEmpty())
        entries.forEach { entry ->
            val encoded = roundTrip(entry.jsonObject)
            assertEquals(entry.toString(), entry, encoded)
        }
    }

    @Test
    fun unknownOpIsRejectedInsteadOfDefaulted() {
        assertThrows(SerializationException::class.java) {
            CoreJson.format.decodeFromString(Command.serializer(), """{"op":"noSuchOp"}""")
        }
    }

    private fun roundTrip(entry: JsonObject): JsonElement {
        val scope = entry.getValue("scope").jsonPrimitive.content
        return when (scope) {
            "project" -> {
                val body = JsonObject(entry - "scope")
                CommandWire.project(CoreJson.format.decodeFromJsonElement(ProjectCommand.serializer(), body))
            }
            "timeline" -> {
                val sequenceId = entry.getValue("sequenceId").jsonPrimitive.content
                val body = JsonObject(entry - "scope" - "sequenceId")
                CommandWire.timeline(sequenceId, CoreJson.format.decodeFromJsonElement(Command.serializer(), body))
            }
            else -> throw SerializationException("unknown scope $scope")
        }
    }
}
