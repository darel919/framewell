package app.framewell.ui.timeline

import app.framewell.audio.analysis.TimeRange
import app.framewell.editor.commandList
import app.framewell.editor.interactionCall
import app.framewell.editor.putIds
import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.model.Project
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal enum class RangeRefusal { LockedLink, MisalignedLink, KeyframedStart }

internal sealed interface RangeDeletePlan {
    data class Ready(val commands: List<Command>) : RangeDeletePlan
    data class Refused(val reason: RangeRefusal) : RangeDeletePlan
}

internal fun rangeDeletePlan(project: Project, range: TimeRange): RangeDeletePlan {
    val reply = interactionCall("rangeDelete", project) {
        put("startUs", range.startUs)
        put("endUs", range.endUs)
    }.jsonObject
    return when (reply.getValue("status").jsonPrimitive.content) {
        "ready" -> RangeDeletePlan.Ready(reply.getValue("commands").commandList())
        else -> RangeDeletePlan.Refused(RangeRefusal.valueOf(reply.getValue("reason").jsonPrimitive.content))
    }
}

fun rippleDeleteCommands(project: Project, clipIds: Collection<String>): List<Command> =
    editCommands("rippleDelete", project) { putIds("clipIds", clipIds) }

fun moveCommands(project: Project, group: Set<String>, primaryId: String, deltaUs: Long, targetTrackId: String): List<Command> =
    editCommands("moveClips", project) {
        putIds("clipIds", group)
        put("primaryId", primaryId)
        put("deltaUs", deltaUs)
        put("targetTrackId", targetTrackId)
    }

fun splitAtPlayheadCommands(project: Project, selectedIds: Set<String>, linked: Boolean, atUs: Long): List<Command> =
    editCommands("splitAtPlayhead", project) {
        putIds("selectedIds", selectedIds)
        put("linked", linked)
        put("atUs", atUs)
    }

fun deleteSelectionCommands(project: Project, selectedIds: Set<String>, linked: Boolean, ripple: Boolean): List<Command> =
    editCommands("deleteSelection", project) {
        putIds("selectedIds", selectedIds)
        put("linked", linked)
        put("ripple", ripple)
    }

fun trimAtPlayheadCommands(project: Project, selectedIds: Set<String>, linked: Boolean, atUs: Long, edge: Edge): List<Command> =
    editCommands("trimAtPlayhead", project) {
        putIds("selectedIds", selectedIds)
        put("linked", linked)
        put("atUs", atUs)
        put("edge", edge.name)
    }

fun linkSelectionCommands(project: Project, selectedIds: Set<String>, linkId: String): List<Command> =
    editCommands("linkSelection", project) {
        putIds("selectedIds", selectedIds)
        put("linkId", linkId)
    }

fun unlinkSelectionCommands(project: Project, selectedIds: Set<String>): List<Command> =
    editCommands("unlinkSelection", project) { putIds("selectedIds", selectedIds) }

private fun editCommands(op: String, project: Project, fields: JsonObjectBuilder.() -> Unit): List<Command> =
    interactionCall(op, project, fields).commandList()
