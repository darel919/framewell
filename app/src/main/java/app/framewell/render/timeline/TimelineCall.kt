package app.framewell.render.timeline

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import kotlinx.serialization.SerializationStrategy
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.content
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long

internal fun timelineCall(op: String, project: Project, fields: JsonObjectBuilder.() -> Unit = {}): JsonElement =
    askCore("reference", op) {
        put("project", modelJson(Project.serializer(), project))
        fields()
    }

internal fun <T> modelJson(serializer: SerializationStrategy<T>, value: T): JsonElement =
    CoreJson.format.encodeToJsonElement(serializer, value)

internal fun JsonObject.longField(key: String): Long = getValue(key).jsonPrimitive.long

internal fun JsonObject.intField(key: String): Int = getValue(key).jsonPrimitive.int

internal fun JsonObject.stringField(key: String): String = getValue(key).jsonPrimitive.content

internal fun JsonObject.booleanField(key: String): Boolean = getValue(key).jsonPrimitive.boolean
