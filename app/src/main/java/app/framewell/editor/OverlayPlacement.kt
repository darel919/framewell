package app.framewell.editor

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.model.Track
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal fun overlayTrack(project: Project, clip: Clip, selectedTrackId: String?): Track? {
    val reply = askCore("playback", "overlayTrack") {
        put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
        put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), clip))
        put("selectedTrackId", selectedTrackId)
    }
    return if (reply is JsonNull) null else project.tracks[reply.jsonPrimitive.int]
}
