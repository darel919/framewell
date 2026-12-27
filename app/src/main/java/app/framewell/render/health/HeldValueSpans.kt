package app.framewell.render.health

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.put

@Serializable
internal data class HeldSpan(val startUs: Long, val endUs: Long, val fields: List<String>)

internal fun isHeldAt(spans: List<HeldSpan>, timeUs: Long): Boolean =
    spans.any { timeUs >= it.startUs && timeUs < it.endUs }

internal fun loadHeldSpans(project: Project): List<HeldSpan> {
    val reply = askCore("playback", "heldSpans") {
        put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
    }
    return CoreJson.format.decodeFromJsonElement(ListSerializer(HeldSpan.serializer()), reply)
}
