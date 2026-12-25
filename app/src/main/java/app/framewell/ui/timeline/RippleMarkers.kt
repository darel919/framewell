package app.framewell.ui.timeline

import app.framewell.audio.analysis.TimeRange
import app.framewell.engine.Command
import app.framewell.model.Marker

internal fun rippleMarkerCommands(markers: List<Marker>, edits: List<RippleEdit>): List<Command> {
    val removed = edits.filter { it.shiftUs < 0L }.map { TimeRange(it.atUs + it.shiftUs, it.atUs) }
    val inserted = edits.filter { it.shiftUs > 0L }.map { it.atUs to it.shiftUs }.distinct()
    return markerCommands(markers, removed, inserted)
}

internal fun rangeDeleteMarkerCommands(markers: List<Marker>, range: TimeRange): List<Command> =
    markerCommands(markers, listOf(range), emptyList())

private fun markerCommands(markers: List<Marker>, removed: List<TimeRange>, inserted: List<Pair<Long, Long>>): List<Command> {
    val merged = mergeRanges(removed)
    return markers.mapNotNull { marker ->
        val timeUs = marker.timeUs - removedBefore(merged, marker.timeUs) + insertedBefore(inserted, marker.timeUs)
        if (timeUs == marker.timeUs) null else Command.UpdateMarker(marker.copy(timeUs = timeUs))
    }
}

private fun removedBefore(ranges: List<TimeRange>, timeUs: Long): Long =
    ranges.sumOf { (minOf(timeUs, it.endUs) - it.startUs).coerceAtLeast(0L) }

private fun insertedBefore(inserts: List<Pair<Long, Long>>, timeUs: Long): Long =
    inserts.sumOf { (atUs, shiftUs) -> if (atUs <= timeUs) shiftUs else 0L }

private fun mergeRanges(ranges: List<TimeRange>): List<TimeRange> {
    val merged = mutableListOf<TimeRange>()
    for (range in ranges.sortedBy { it.startUs }) {
        val last = merged.lastOrNull()
        if (last != null && range.startUs <= last.endUs) {
            merged[merged.lastIndex] = TimeRange(last.startUs, maxOf(last.endUs, range.endUs))
        } else {
            merged += range
        }
    }
    return merged
}
