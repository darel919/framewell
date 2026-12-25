package app.framewell.ui.timeline

import app.framewell.engine.ClipMove
import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.engine.TrimMode
import app.framewell.model.Clip
import app.framewell.model.Project

fun setLinkCommands(clips: List<Clip>, linkId: String?): List<Command> =
    clips.map { Command.UpdateClip(it.copy(linkId = linkId)) }

fun splitCommands(clips: List<Clip>, atUs: Long): List<Command> =
    clips.filter { atUs > it.startUs && atUs < it.endUs }.map { Command.Split(it.id, atUs) }

fun removeCommands(clipIds: Collection<String>, ripple: Boolean): List<Command> =
    clipIds.map { Command.RemoveClip(it, ripple) }

fun moveCommands(project: Project, group: Set<String>, primaryId: String, deltaUs: Long, targetTrackId: String): List<Command> {
    val clips = group.mapNotNull { project.clipById(it) }
    val earliest = clips.minOfOrNull { it.startUs } ?: return emptyList()
    val delta = deltaUs.coerceAtLeast(-earliest)
    val moves = clips.mapNotNull { clip ->
        val currentTrack = project.trackOfClip(clip.id) ?: return@mapNotNull null
        val trackId = if (clip.id == primaryId) targetTrackId else currentTrack.id
        ClipMove(clip.id, trackId, clip.startUs + delta)
    }
    return listOf(Command.MoveClips(moves))
}

fun trimCommands(project: Project, clipIds: Collection<String>, edge: Edge, deltaUs: Long, mode: TrimMode): List<Command> {
    if (mode == TrimMode.ripple) return rippleTrimCommands(project, clipIds, edge, deltaUs)
    return clipIds.map { Command.Trim(it, edge, deltaUs, mode) }
}

fun slipCommands(clipIds: Collection<String>, deltaUs: Long): List<Command> =
    clipIds.map { Command.Slip(it, deltaUs) }
