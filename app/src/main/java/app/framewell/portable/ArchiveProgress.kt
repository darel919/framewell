package app.framewell.portable

import java.io.FilterInputStream
import java.io.InputStream
import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.ensureActive

data class ArchiveProgress(val doneBytes: Long, val totalBytes: Long) {
    val fraction: Float?
        get() = if (totalBytes > 0L) (doneBytes.toFloat() / totalBytes).coerceIn(0f, 1f) else null
}

internal class ProgressReporter(
    private val totalBytes: Long,
    private val context: CoroutineContext,
    private val report: (ArchiveProgress) -> Unit,
) {
    private var reportedBytes = 0L

    fun update(doneBytes: Long) {
        context.ensureActive()
        val complete = totalBytes > 0L && doneBytes >= totalBytes
        if (!complete && doneBytes - reportedBytes < REPORT_STEP_BYTES) return
        reportedBytes = doneBytes
        report(ArchiveProgress(doneBytes, totalBytes))
    }

    private companion object {
        const val REPORT_STEP_BYTES = 4L shl 20
    }
}

internal class ProgressInputStream(input: InputStream, private val onBytes: (Long) -> Unit) : FilterInputStream(input) {
    private var consumed = 0L

    override fun read(): Int {
        val value = super.read()
        if (value >= 0) advance(1L)
        return value
    }

    override fun read(b: ByteArray, off: Int, len: Int): Int {
        val count = super.read(b, off, len)
        if (count > 0) advance(count.toLong())
        return count
    }

    private fun advance(bytes: Long) {
        consumed += bytes
        onBytes(consumed)
    }
}
