package app.framewell.export

import app.framewell.model.Rate
import kotlin.math.max
import kotlin.math.min

private const val CHUNK_SECONDS = 10

internal data class ChunkSpan(val index: Int, val startUs: Long, val endUs: Long) {
    fun playheadAt(fraction: Float): Long = startUs + ((endUs - startUs) * fraction).toLong()
}

internal fun planChunks(range: ExportRange, rate: Rate): List<ChunkSpan> {
    val chunkUs = rate.timeUs((CHUNK_SECONDS * rate.nominal).toLong())
    val count = max(0L, (range.durationUs + chunkUs - 1) / chunkUs).toInt()
    return List(count) { index ->
        val startUs = range.startUs + index * chunkUs
        ChunkSpan(index, startUs, min(startUs + chunkUs, range.endUs))
    }
}

internal fun List<ChunkSpan>.withoutCheckpoints(isCheckpointed: (Int) -> Boolean): List<ChunkSpan> =
    filterNot { span -> isCheckpointed(span.index) }
