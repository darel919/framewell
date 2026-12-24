package app.framewell.device.benchmark

import java.io.IOException
import java.io.InputStream

private const val READ_CHUNK_BYTES = 1 shl 20
private const val BYTES_PER_MB = 1_048_576f
private const val NANOS_PER_SECOND = 1_000_000_000f

internal fun InputStream.readMbPerSec(budgetBytes: Long): Float = use { stream ->
    val buffer = ByteArray(READ_CHUNK_BYTES)
    var total = 0L
    val startNanos = System.nanoTime()
    while (total < budgetBytes) {
        val wanted = minOf(buffer.size.toLong(), budgetBytes - total).toInt()
        val read = stream.read(buffer, 0, wanted)
        if (read < 0) break
        total += read
    }
    val seconds = (System.nanoTime() - startNanos).coerceAtLeast(1L) / NANOS_PER_SECOND
    if (total == 0L) throw IOException("Nothing to read")
    total / BYTES_PER_MB / seconds
}
