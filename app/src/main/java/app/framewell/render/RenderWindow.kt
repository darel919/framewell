package app.framewell.render

import app.framewell.engine.CoreJson
import app.framewell.model.Project
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

@Serializable
internal data class RenderWindow(val startUs: Long, val endUs: Long) {
    val durationUs: Long get() = endUs - startUs

    companion object {
        fun of(project: Project, options: RenderOptions): RenderWindow {
            val reply = renderCall("renderWindow", project) {
                put("startUs", options.startUs)
                put("endUs", options.endUs)
            }
            return CoreJson.format.decodeFromJsonElement(RenderWindow.serializer(), reply)
        }
    }
}
