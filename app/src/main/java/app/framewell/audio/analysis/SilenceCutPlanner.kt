package app.framewell.audio.analysis

import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.engine.TrimMode
import app.framewell.model.Clip

data class CutTarget(val clip: Clip, val trackLocked: Boolean)

enum class CutRefusal { Locked, Misaligned, Keyframed, NothingToKeep }

sealed interface CutPlan {
    data class Ready(val commands: List<Command>) : CutPlan
    data class Refused(val reason: CutRefusal) : CutPlan
}

fun planSilenceCuts(targets: List<CutTarget>, ranges: List<TimeRange>): CutPlan {
    val primary = targets.firstOrNull()?.clip ?: return CutPlan.Ready(emptyList())
    if (ranges.isEmpty()) return CutPlan.Ready(emptyList())
    refusalFor(targets, primary, ranges)?.let { return CutPlan.Refused(it) }
    return CutPlan.Ready(targets.flatMap { cutCommands(it.clip, ranges) })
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
    val split: List<Command> = if (range.endUs < currentEnd) listOf(Command.Split(clip.id, range.endUs)) else emptyList()
    val cut: Command = if (range.startUs == clip.startUs) {
        Command.RemoveClip(clip.id, ripple = true)
    } else {
        Command.Trim(clip.id, Edge.end, range.startUs - range.endUs, TrimMode.ripple)
    }
    return split + cut
}
