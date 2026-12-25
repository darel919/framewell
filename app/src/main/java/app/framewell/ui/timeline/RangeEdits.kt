package app.framewell.ui.timeline

import app.framewell.audio.analysis.TimeRange
import app.framewell.engine.ClipMove
import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.engine.TrimMode
import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.model.Track

internal enum class RangeRefusal { LockedLink, MisalignedLink, KeyframedStart }

internal sealed interface RangeDeletePlan {
    data class Ready(val commands: List<Command>) : RangeDeletePlan
    data class Refused(val reason: RangeRefusal) : RangeDeletePlan
}

private class TrackCut(val edits: List<Command>, val moves: List<ClipMove>)

internal fun clipsInRange(project: Project, range: TimeRange): List<Clip> = project.tracks
    .flatMap { it.clips }
    .filter { it.startUs < range.endUs && it.endUs > range.startUs }
    .sortedBy { it.startUs }

internal fun rangeDeletePlan(project: Project, range: TimeRange): RangeDeletePlan {
    refusalFor(project, range)?.let { return RangeDeletePlan.Refused(it) }
    val cuts = project.tracks.filter { !it.locked }.map { trackCut(it, range) }
    val moves = cuts.flatMap { it.moves }
    val moveCommands: List<Command> = if (moves.isEmpty()) emptyList() else listOf(Command.MoveClips(moves))
    val commands = cuts.flatMap { it.edits } + moveCommands + rangeDeleteMarkerCommands(project.markers, range)
    return RangeDeletePlan.Ready(commands)
}

private fun refusalFor(project: Project, range: TimeRange): RangeRefusal? {
    val affected = project.tracks.filter { !it.locked }.flatMap { it.clips }.filter { it.endUs > range.startUs }
    val affectedLinks = affected.mapNotNullTo(HashSet()) { it.linkId }
    val linked = project.tracks
        .flatMap { track -> track.clips.map { track.locked to it } }
        .filter { (_, clip) -> clip.linkId?.let { it in affectedLinks } == true }
    return when {
        linked.any { (locked, _) -> locked } -> RangeRefusal.LockedLink
        linked.groupBy { (_, clip) -> clip.linkId }.values.any { isMisaligned(it) } -> RangeRefusal.MisalignedLink
        affected.any { it.isCutAtStart(range) && it.hasKeyframes() } -> RangeRefusal.KeyframedStart
        else -> null
    }
}

private fun isMisaligned(group: List<Pair<Boolean, Clip>>): Boolean =
    group.map { (_, clip) -> clip.startUs to clip.durationUs }.distinct().size > 1

private fun Clip.isCutAtStart(range: TimeRange): Boolean =
    startUs >= range.startUs && startUs < range.endUs && endUs > range.endUs

private fun Clip.hasKeyframes(): Boolean = keyframes.values.any { it.isNotEmpty() }

private fun trackCut(track: Track, range: TimeRange): TrackCut {
    val spanning = track.clips.firstOrNull { it.startUs < range.startUs && it.endUs > range.endUs }
    return if (spanning == null) sweepTrack(track, range) else splitAndRipple(spanning, range)
}

private fun splitAndRipple(clip: Clip, range: TimeRange): TrackCut = TrackCut(
    edits = listOf(
        Command.Split(clip.id, range.endUs),
        Command.Trim(clip.id, Edge.end, range.startUs - range.endUs, TrimMode.ripple),
    ),
    moves = emptyList(),
)

private fun sweepTrack(track: Track, range: TimeRange): TrackCut {
    val edits = mutableListOf<Command>()
    val moves = mutableListOf<ClipMove>()
    for (clip in track.clips) {
        when {
            clip.endUs <= range.startUs -> Unit
            clip.startUs >= range.endUs -> moves += ClipMove(clip.id, track.id, clip.startUs - range.durationUs)
            clip.startUs >= range.startUs && clip.endUs <= range.endUs -> edits += Command.RemoveClip(clip.id, ripple = false)
            clip.startUs < range.startUs -> edits += Command.Trim(clip.id, Edge.end, range.startUs - clip.endUs, TrimMode.normal)
            else -> {
                edits += Command.Trim(clip.id, Edge.start, range.endUs - clip.startUs, TrimMode.normal)
                moves += ClipMove(clip.id, track.id, range.startUs)
            }
        }
    }
    return TrackCut(edits, moves)
}
