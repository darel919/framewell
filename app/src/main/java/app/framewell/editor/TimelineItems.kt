package app.framewell.editor

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.Generator
import app.framewell.model.Project
import app.framewell.model.TrackKind
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

@Serializable
data class NewTrack(val kind: TrackKind, val number: Int, val id: String)

fun nextTrackNumber(project: Project, kind: TrackKind): Int =
    interactionCall("nextTrackNumber", project) { put("kind", kind.name) }.jsonPrimitive.int

fun newTimelineClip(kind: ClipKind, name: String, startUs: Long, generator: Generator? = null): Clip {
    val generatorJson: JsonElement = generator?.let { CoreJson.format.encodeToJsonElement(Generator.serializer(), it) } ?: JsonNull
    val reply = askCore("interaction", "newClip") {
        put("kind", kind.name)
        put("name", name)
        put("startUs", startUs)
        put("generator", generatorJson)
    }
    return CoreJson.format.decodeFromJsonElement(Clip.serializer(), reply)
}
