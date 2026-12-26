package app.framewell.engine

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put

internal object CommandWire {
    fun timeline(sequenceId: String, command: Command): JsonObject =
        scoped("timeline", sequenceId, CoreJson.format.encodeToJsonElement(Command.serializer(), command))

    fun project(command: ProjectCommand): JsonObject =
        scoped("project", null, CoreJson.format.encodeToJsonElement(ProjectCommand.serializer(), command))

    private fun scoped(scope: String, sequenceId: String?, body: JsonElement): JsonObject = buildJsonObject {
        put("scope", scope)
        if (sequenceId != null) put("sequenceId", sequenceId)
        body.jsonObject.forEach { (key, value) -> put(key, value) }
    }
}
