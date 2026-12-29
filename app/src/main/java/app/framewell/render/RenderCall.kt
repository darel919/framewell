package app.framewell.render

import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.render.timeline.modelJson
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.put

internal fun renderCall(op: String, project: Project, fields: JsonObjectBuilder.() -> Unit = {}): JsonElement =
    askCore("render", op) {
        put("project", modelJson(Project.serializer(), project))
        fields()
    }
