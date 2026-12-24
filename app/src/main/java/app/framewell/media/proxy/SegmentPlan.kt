package app.framewell.media.proxy

import java.io.File
import kotlin.math.min

internal const val SEGMENT_US = 10_000_000L

internal data class Segment(val index: Int, val startUs: Long, val endUs: Long) {
    val lengthUs: Long get() = endUs - startUs
}

internal data class SegmentFile(val file: File, val lengthUs: Long)

internal fun planSegments(durationUs: Long): List<Segment> {
    val count = ((durationUs + SEGMENT_US - 1) / SEGMENT_US).toInt()
    return List(count) { index ->
        val start = index * SEGMENT_US
        Segment(index, start, min(durationUs, start + SEGMENT_US))
    }
}
