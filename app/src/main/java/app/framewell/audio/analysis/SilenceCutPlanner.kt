package app.framewell.audio.analysis

import app.framewell.engine.ClipMove
import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.engine.TrimMode
import app.framewell.model.Clip
import app.framewell.model.Marker

data class CutTarget(val clip: Clip, val trackLocked: Boolean)

data class CutFollower(val clip: Clip, val trackId: String, val trackLocked: Boolean)

enum class CutRefusal { Locked, Misaligned, Keyframed, NothingToKeep }

sealed interface CutPlan {
    data class Ready(val commands: List<Command>) : CutPlan
    data class Refused(val reason: CutRefusal) : CutPlan
}

fun planSilenceCuts(
    targets: List<CutTarget>,
    ranges: List<TimeRange>,
    followers: List<CutFollower> = emptyList(),
    markers: List<Marker> = emptyList(),
): CutPlan {
    val primary = targets.firstOrNull()?.clip ?: return CutPlan.Ready(emptyList())
    if (ranges.isEmpty()) return CutPlan.Ready(emptyList())
    refusalFor(targets, primary, ranges)?.let { return CutPlan.Refused(it) }
    if (followers.any { it.trackLocked }) return CutPlan.Refused(CutRefusal.Locked)
    val cuts = targets.flatMap { cutCommands(it.clip, ranges) }
    return CutPlan.Ready(cuts + followerMoves(followers, ranges) + markerMoves(markers, ranges))
}

private fun followerMoves(followers: List<CutFollower>, ranges: List<TimeRange>): List<Command> {
    val removedUs = ranges.sumOf { it.durationUs }
    val moves = followers.map { ClipMove(it.clip.id, it.trackId, it.clip.startUs - removedUs) }
    return if (moves.isEmpty()) emptyList() else listOf(Command.MoveClips(moves))
}

private fun markerMoves(markers: List<Marker>, ranges: List<TimeRange>): List<Command> = markers.mapNotNull { marker ->
    val removedUs = ranges.sumOf { (minOf(marker.timeUs, it.endUs) - it.startUs).coerceAtLeast(0L) }
    if (removedUs == 0L) null else Command.UpdateMarker(marker.copy(timeUs = marker.timeUs - removedUs))
}

private fun refusalFor(targets: List<CutTarget>, primary: Clip, ranges: List<TimeRange>): CutRefusal? = when {
    targets.any { it.trackLocked } -> CutRefusal.Locked
    targets.any { it.clip.startUs != primary.startUs || it.clip.durationUs != primary.durationUs } -> CutRefusal.Misaligned
    targets.any { target -> target.clip.keyframes.values.any { it.isNotEmpty() } } -> CutRefusal.Keyframed
    ranges.sumOf { it.durationUs } >= primary.durationUs -> CutRefusal.NothingToKeep
    else -> null
}

private fun cutCommands(clip: Clip, ranges: List<TimeRange>): List<Command> {
    var currentEnd = clip.endUs
    return ranges.asReversed().flatMap { range ->
        val commands = removeRange(clip, range, currentEnd)
        currentEnd = range.startUs
        commands
    }
}

private fun removeRange(clip: Clip, range: TimeRange, currentEnd: Long): List<Command> {
    if (range.startUs == clip.startUs) {
        return listOf(Command.Trim(clip.id, Edge.start, range.durationUs, TrimMode.ripple))
    }
    val split: List<Command> = if (range.endUs < currentEnd) listOf(Command.Split(clip.id, range.endUs)) else emptyList()
    return split + Command.Trim(clip.id, Edge.end, range.startUs - range.endUs, TrimMode.ripple)
}
