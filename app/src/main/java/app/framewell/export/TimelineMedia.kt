package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.put

internal fun neededMediaIds(project: Project): List<String> = askCore("export", "neededMediaIds") {
    putProject(project)
}.jsonArray.map(CoreJson::string)

internal fun JsonObjectBuilder.putProject(project: Project) {
    put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
}
