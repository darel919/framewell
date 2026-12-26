package app.framewell.ui.captions

import app.framewell.engine.ClipMove
import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.ui.time.secondsTextToUs

enum class ShiftDirection { later, earlier }

sealed interface ShiftBlock {
    data object BeforeStart : ShiftBlock
    data object Overlap : ShiftBlock
    data object Missing : ShiftBlock
    data class Locked(val trackName: String) : ShiftBlock
}

sealed interface ShiftPlan {
    data class Ready(val moves: List<ClipMove>) : ShiftPlan
    data class Blocked(val reason: ShiftBlock) : ShiftPlan
}

internal fun shiftDeltaUs(direction: ShiftDirection, amountSeconds: String): Long? {
    val amount = secondsTextToUs(amountSeconds)?.takeIf { it > 0L } ?: return null
    return if (direction == ShiftDirection.later) amount else -amount
}

internal fun planCaptionShift(project: Project, clipIds: Set<String>, deltaUs: Long): ShiftPlan {
    val moving = project.tracks.flatMap { track -> track.clips.filter { it.id in clipIds }.map { track to it } }
    if (moving.size != clipIds.size) return ShiftPlan.Blocked(ShiftBlock.Missing)
    val block = moving.firstNotNullOfOrNull { (track, clip) -> shiftBlockOf(track, clip, deltaUs, clipIds) }
    if (block != null) return ShiftPlan.Blocked(block)
    return ShiftPlan.Ready(moving.map { (track, clip) -> ClipMove(clip.id, track.id, clip.startUs + deltaUs) })
}

private fun shiftBlockOf(track: Track, clip: Clip, deltaUs: Long, clipIds: Set<String>): ShiftBlock? {
    val start = clip.startUs + deltaUs
    val end = clip.endUs + deltaUs
    return when {
        track.locked -> ShiftBlock.Locked(track.name)
        start < 0L -> ShiftBlock.BeforeStart
        track.clips.any { it.id !in clipIds && it.startUs < end && start < it.endUs } -> ShiftBlock.Overlap
        else -> null
    }
}
