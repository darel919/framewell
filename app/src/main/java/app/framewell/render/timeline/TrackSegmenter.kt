package app.framewell.render.timeline

import app.framewell.model.Track
import app.framewell.render.RenderContext

internal class TrackSegmenter(private val context: RenderContext) {
    fun segments(track: Track): List<Segment> {
        val segments = mutableListOf<Segment>()
        var cursor = context.window.startUs
        for (clip in track.clips.sortedBy { it.startUs }) {
            val start = maxOf(clip.startUs, cursor)
            val end = minOf(clip.endUs, context.window.endUs)
            if (end <= start) continue
            appendGap(segments, cursor, start)
            segments += SegmentClassifier.classify(track, clip, context.project, start, end)
            cursor = end
        }
        appendGap(segments, cursor, context.window.endUs)
        return segments
    }

    private fun appendGap(segments: MutableList<Segment>, fromUs: Long, toUs: Long) {
        if (toUs > fromUs) segments += GapSegment(fromUs, toUs, black = false)
    }
}
