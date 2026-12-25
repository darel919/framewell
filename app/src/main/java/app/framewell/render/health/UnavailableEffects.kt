package app.framewell.render.health

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.put

@Serializable
internal data class UnavailableSpan(val startUs: Long, val endUs: Long, val effects: List<String>)

internal fun loadUnavailableSpans(project: Project, fallbackActive: Boolean): List<UnavailableSpan> {
    val reply = askCore("playback", "unavailableSpans") {
        put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
        put("fallbackActive", fallbackActive)
    }
    return CoreJson.format.decodeFromJsonElement(ListSerializer(UnavailableSpan.serializer()), reply)
}
