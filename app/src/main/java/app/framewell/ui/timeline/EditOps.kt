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

fun rippleDeleteCommands(project: Project, clipIds: Collection<String>): List<Command> {
    val removed = clipIds.mapNotNull { project.clipById(it) }
    val removedByTrack = removed.groupBy { project.trackOfClip(it.id)?.id }
    val followers = project.tracks
        .filter { it.id !in removedByTrack }
        .flatMap { track -> track.clips.mapNotNull { rippleFollower(project, removedByTrack, track.id, it) } }
    val moves = if (followers.isEmpty()) emptyList() else listOf(Command.MoveClips(followers))
    return removeCommands(clipIds, ripple = true) + moves
}

private fun rippleFollower(project: Project, removedByTrack: Map<String?, List<Clip>>, trackId: String, clip: Clip): ClipMove? {
    val linkId = clip.linkId ?: return null
    val shiftUs = removedByTrack.maxOf { (removedTrackId, removed) ->
        val partner = project.tracks.firstOrNull { it.id == removedTrackId }?.clips?.firstOrNull { it.linkId == linkId }
        if (partner == null) 0L else removed.filter { it.startUs < partner.startUs }.sumOf { it.durationUs }
    }
    return if (shiftUs == 0L) null else ClipMove(clip.id, trackId, clip.startUs - shiftUs)
}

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

fun trimCommands(clipIds: Collection<String>, edge: Edge, deltaUs: Long, mode: TrimMode): List<Command> =
    clipIds.map { Command.Trim(it, edge, deltaUs, mode) }

fun slipCommands(clipIds: Collection<String>, deltaUs: Long): List<Command> =
    clipIds.map { Command.Slip(it, deltaUs) }
