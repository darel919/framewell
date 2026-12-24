package app.framewell.engine

import app.framewell.coreFixture
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.Json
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
            val op = entry.jsonObject.getValue("op").jsonPrimitive.content
            val command = CoreJson.format.decodeFromJsonElement(Command.serializer(), entry)
            assertEquals(op, entry, CoreJson.format.encodeToJsonElement(Command.serializer(), command))
        }
    }

    @Test
    fun unknownOpIsRejectedInsteadOfDefaulted() {
        assertThrows(SerializationException::class.java) {
            CoreJson.format.decodeFromString(Command.serializer(), """{"op":"noSuchOp"}""")
        }
    }
}
