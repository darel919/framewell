package app.framewell.ui.timeline

import app.framewell.editor.commandList
import app.framewell.editor.interactionCall
import app.framewell.editor.putIds
import app.framewell.engine.Command
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Project
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.put

enum class DragGrab { Body, TrimStart, TrimEnd }

@Serializable
data class ClipFrame(
    val clipId: String,
    val trackId: String,
    val startUs: Long,
    val durationUs: Long,
    val sourceInUs: Long,
)

@Serializable
data class DragPreview(val group: Set<String>, val frames: List<ClipFrame>, val snapLocked: Boolean = false)

fun frameOf(clip: Clip, trackId: String, drag: DragPreview?): ClipFrame =
    drag?.frames?.firstOrNull { it.clipId == clip.id }
        ?: ClipFrame(clip.id, trackId, clip.startUs, clip.durationUs, clip.sourceInUs)

fun beginDrag(
    project: Project,
    clipId: String,
    grab: DragGrab,
    tool: EditTool,
    selectedIds: Set<String>,
    linked: Boolean,
    playheadUs: Long,
    snapping: Boolean,
    thresholdUs: Long,
): DragPreview? = previewOf(
    interactionCall("beginDrag", project) {
        put("clipId", clipId)
        put("grab", grab.name)
        put("tool", tool.name)
        putIds("selectedIds", selectedIds)
        put("linked", linked)
        put("playheadUs", playheadUs)
        put("snapping", snapping)
        put("thresholdUs", thresholdUs)
    },
)

fun updateDrag(deltaUs: Long, hoveredTrackId: String?): DragPreview? = previewOf(
    askCore("interaction", "updateDrag") {
        put("deltaUs", deltaUs)
        put("hoveredTrackId", hoveredTrackId)
    },
)

fun finishDrag(project: Project): List<Command> = interactionCall("finishDrag", project) {}.commandList()

fun cancelDrag() {
    askCore("interaction", "cancelDrag") {}
}

private fun previewOf(reply: JsonElement): DragPreview? =
    if (reply is JsonNull) null else CoreJson.format.decodeFromJsonElement(DragPreview.serializer(), reply)
