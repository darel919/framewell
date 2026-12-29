package app.framewell.ui.timeline

import app.framewell.audio.analysis.TimeRange
import app.framewell.editor.idList
import app.framewell.editor.interactionCall
import app.framewell.editor.putIds
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Project
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

fun expandLinked(project: Project, clipIds: Set<String>, linked: Boolean): Set<String> =
    interactionCall("expandLinked", project) {
        putIds("clipIds", clipIds)
        put("linked", linked)
    }.idList().toSet()

fun forwardOnTrack(project: Project, clipId: String): Set<String> =
    interactionCall("forwardOnTrack", project) { put("clipId", clipId) }.idList().toSet()

fun selectedTargets(project: Project, selectedIds: Set<String>, linked: Boolean): List<Clip> {
    val reply = interactionCall("selectedTargets", project) {
        putIds("selectedIds", selectedIds)
        put("linked", linked)
    }
    return clipsOf(project, reply)
}

fun unlockedClips(project: Project, clipIds: Set<String>): List<Clip> {
    val reply = interactionCall("unlockedClips", project) { putIds("clipIds", clipIds) }
    return clipsOf(project, reply)
}

fun clipsInRange(project: Project, span: TimeRange): List<Clip> {
    val reply = interactionCall("clipsInRange", project) {
        put("startUs", span.startUs)
        put("endUs", span.endUs)
    }
    return clipsOf(project, reply)
}

fun selectsOnLongPress(selectedIds: Set<String>, clipId: String): Boolean =
    askCore("interaction", "selectsOnLongPress") {
        putIds("selectedIds", selectedIds)
        put("clipId", clipId)
    }.jsonPrimitive.boolean

private fun clipsOf(project: Project, ids: JsonElement): List<Clip> = ids.idList().mapNotNull { project.clipById(it) }
