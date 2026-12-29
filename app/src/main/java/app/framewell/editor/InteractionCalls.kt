package app.framewell.editor

import app.framewell.engine.Command
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal fun interactionCall(op: String, project: Project, fields: JsonObjectBuilder.() -> Unit): JsonElement =
    askCore("interaction", op) {
        put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
        fields()
    }

internal fun JsonObjectBuilder.putIds(key: String, ids: Collection<String>) {
    put(key, JsonArray(ids.map { JsonPrimitive(it) }))
}

internal fun JsonElement.idList(): List<String> = jsonArray.map { it.jsonPrimitive.content }

internal fun JsonElement.commandList(): List<Command> =
    CoreJson.format.decodeFromJsonElement(ListSerializer(Command.serializer()), this)
