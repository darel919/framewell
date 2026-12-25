package app.framewell.ui.timeline

import app.framewell.engine.ClipMove
import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.engine.TrimMode
import app.framewell.model.Clip
import app.framewell.model.Project
import kotlin.math.abs

internal data class RippleEdit(val trackId: String, val atUs: Long, val shiftUs: Long)

fun rippleDeleteCommands(project: Project, clipIds: Collection<String>): List<Command> =
    rippleCommands(
        project,
        removeCommands(clipIds, ripple = true),
        editsOf(project, clipIds) { -it.durationUs },
        clipIds.toSet(),
    )

fun rippleTrimCommands(project: Project, clipIds: Collection<String>, edge: Edge, deltaUs: Long): List<Command> {
    val shiftUs = if (edge == Edge.end) deltaUs else -deltaUs
    val trims = clipIds.map { Command.Trim(it, edge, deltaUs, TrimMode.ripple) }
    return rippleCommands(project, trims, editsOf(project, clipIds) { shiftUs }, clipIds.toSet())
}

private fun editsOf(project: Project, clipIds: Collection<String>, shiftUs: (Clip) -> Long): List<RippleEdit> =
    clipIds.mapNotNull { project.clipById(it) }.mapNotNull { clip ->
        project.trackOfClip(clip.id)?.let { RippleEdit(it.id, clip.endUs, shiftUs(clip)) }
    }

private fun rippleCommands(
    project: Project,
    prefix: List<Command>,
    edits: List<RippleEdit>,
    editedClips: Set<String>,
): List<Command> {
    val moves = followerMoves(project, edits, editedClips)
    val moveCommands: List<Command> = if (moves.isEmpty()) emptyList() else listOf(Command.MoveClips(moves))
    return prefix + moveCommands + rippleMarkerCommands(project.markers, edits)
}

private fun followerMoves(project: Project, edits: List<RippleEdit>, editedClips: Set<String>): List<ClipMove> {
    val shiftByLink = linkShifts(project, edits, edits.mapTo(HashSet()) { it.trackId })
    return project.tracks.flatMap { track ->
        track.clips.filter { it.id !in editedClips }.mapNotNull { clip ->
            val shiftUs = clip.linkId?.let { shiftByLink[it] } ?: 0L
            val alreadyUs = shiftAt(edits, track.id, clip.startUs)
            if (shiftUs == 0L || shiftUs == alreadyUs) null else ClipMove(clip.id, track.id, clip.startUs + shiftUs)
        }
    }
}

private fun linkShifts(project: Project, edits: List<RippleEdit>, editedTracks: Set<String>): Map<String, Long> {
    val shifts = HashMap<String, Long>()
    for (track in project.tracks) {
        if (track.id !in editedTracks) continue
        for (clip in track.clips) {
            val linkId = clip.linkId ?: continue
            val shiftUs = shiftAt(edits, track.id, clip.startUs)
            if (abs(shiftUs) > abs(shifts[linkId] ?: 0L)) shifts[linkId] = shiftUs
        }
    }
    return shifts
}

private fun shiftAt(edits: List<RippleEdit>, trackId: String, startUs: Long): Long =
    edits.sumOf { if (it.trackId == trackId && it.atUs <= startUs) it.shiftUs else 0L }
