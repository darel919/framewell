package app.framewell.engine

import app.framewell.model.Project
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

class CoreException(message: String?) : RuntimeException(message)

object CoreJson {
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        classDiscriminator = "type"
    }

    val format: Json get() = json

    fun unwrap(response: String): JsonElement {
        val root = json.parseToJsonElement(response).jsonObject
        if (root.getValue("ok").jsonPrimitive.boolean) return root.getValue("data")
        throw CoreException(root["error"]?.jsonPrimitive?.content ?: "Unknown core error")
    }

    fun string(element: JsonElement): String = element.jsonPrimitive.content

    fun sessionState(data: JsonElement): SessionState {
        val fields = data.jsonObject
        fun flag(name: String) = fields[name]?.jsonPrimitive?.boolean ?: false
        return SessionState(
            project = json.decodeFromJsonElement(Project.serializer(), fields.getValue("project")),
            canUndo = flag("canUndo"),
            canRedo = flag("canRedo"),
            restoredFromBackup = flag("restoredFromBackup"),
            readOnly = flag("readOnly"),
        )
    }
}
