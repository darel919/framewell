package app.framewell.export

import kotlin.math.min

internal const val CHUNK_DURATION_US = 10_000_000L

internal data class ChunkSpan(val index: Int, val startUs: Long, val endUs: Long) {
    fun playheadAt(fraction: Float): Long = startUs + ((endUs - startUs) * fraction).toLong()
}

internal fun planChunks(durationUs: Long): List<ChunkSpan> {
    val count = ((durationUs + CHUNK_DURATION_US - 1) / CHUNK_DURATION_US).toInt()
    return List(count) { index ->
        val startUs = index * CHUNK_DURATION_US
        ChunkSpan(index, startUs, min(startUs + CHUNK_DURATION_US, durationUs))
    }
}
