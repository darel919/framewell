package app.framewell.ui.timeline

import app.framewell.model.Clip
import app.framewell.model.MediaKind
import app.framewell.model.Project
import app.framewell.model.Track

internal class SlideSpan(
    val group: Set<String>,
    val leftIds: Set<String>,
    val rightIds: Set<String>,
    private val minDeltaUs: Long,
    private val maxDeltaUs: Long,
) {
    fun clamp(deltaUs: Long): Long = deltaUs.coerceIn(minDeltaUs, maxDeltaUs.coerceAtLeast(minDeltaUs))
}

private class Bounds(val low: Long, val high: Long) {
    fun and(other: Bounds?): Bounds = if (other == null) this else Bounds(maxOf(low, other.low), minOf(high, other.high))
}

internal fun slideSpan(project: Project, clipId: String): SlideSpan {
    val group = slideGroup(project, clipId)
    val (leftIds, rightIds) = neighbourIds(project, group)
    val bounds = group.fold(Bounds(Long.MIN_VALUE, Long.MAX_VALUE)) { acc, id -> acc.and(clipBounds(project, id)) }
    return SlideSpan(group, leftIds, rightIds, bounds.low, bounds.high)
}

private fun slideGroup(project: Project, clipId: String): Set<String> {
    val link = project.clipById(clipId)?.linkId ?: return setOf(clipId)
    return project.tracks.flatMap { it.clips }
        .filter { it.id == clipId || it.linkId == link }
        .mapTo(HashSet()) { it.id }
}

private fun neighbourIds(project: Project, group: Set<String>): Pair<Set<String>, Set<String>> {
    val left = HashSet<String>()
    val right = HashSet<String>()
    project.tracks.forEach { track ->
        track.clips.forEachIndexed { index, clip ->
            if (clip.id in group) {
                track.touchingBefore(index)?.let { left += it.id }
                track.touchingAfter(index)?.let { right += it.id }
            }
        }
    }
    return left to right
}

private fun clipBounds(project: Project, clipId: String): Bounds {
    val track = project.tracks.firstOrNull { t -> t.clips.any { it.id == clipId } } ?: return Bounds(0L, 0L)
    val index = track.clips.indexOfFirst { it.id == clipId }
    val clip = track.clips[index]
    val before = track.clips.getOrNull(index - 1)?.let { leftBounds(project, clip, it) }
    val after = track.clips.getOrNull(index + 1)?.let { rightBounds(clip, it) }
    return Bounds(-clip.startUs, Long.MAX_VALUE).and(before).and(after)
}

private fun leftBounds(project: Project, clip: Clip, left: Clip): Bounds =
    if (left.endUs != clip.startUs) {
        Bounds(left.endUs - clip.startUs, Long.MAX_VALUE)
    } else {
        Bounds(MIN_CLIP_US - left.durationUs, extensionLimit(project, left))
    }

private fun rightBounds(clip: Clip, right: Clip): Bounds =
    if (right.startUs != clip.endUs) {
        Bounds(Long.MIN_VALUE, right.startUs - clip.endUs)
    } else {
        Bounds(-(right.sourceInUs / right.speed).toLong(), right.durationUs - MIN_CLIP_US)
    }

private fun extensionLimit(project: Project, clip: Clip): Long {
    val media = project.mediaById(clip.mediaId)
    if (media == null || media.kind == MediaKind.image) return Long.MAX_VALUE
    val sourceLeft = media.durationUs - clip.sourceInUs
    return (sourceLeft / clip.speed).toLong() - clip.durationUs
}

private fun Track.touchingBefore(index: Int): Clip? =
    clips.getOrNull(index - 1)?.takeIf { it.endUs == clips[index].startUs }

private fun Track.touchingAfter(index: Int): Clip? =
    clips.getOrNull(index + 1)?.takeIf { it.startUs == clips[index].endUs }
