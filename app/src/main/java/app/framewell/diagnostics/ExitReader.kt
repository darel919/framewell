package app.framewell.diagnostics

import android.app.ActivityManager
import android.app.ApplicationExitInfo
import java.io.ByteArrayOutputStream
import java.io.InputStream

internal class ExitReader(private val activityManager: ActivityManager, private val packageName: String) {
    fun recordFor(pid: Int, startedAt: Long): ApplicationExitInfo? =
        activityManager.getHistoricalProcessExitReasons(packageName, pid, MAX_RECORDS)
            .firstOrNull { it.timestamp >= startedAt }

    fun trace(info: ApplicationExitInfo): String? =
        info.traceInputStream?.use { String(it.readUpTo(MAX_TRACE_BYTES), Charsets.UTF_8) }

    private fun InputStream.readUpTo(limit: Int): ByteArray {
        val out = ByteArrayOutputStream()
        val buffer = ByteArray(BUFFER_BYTES)
        while (out.size() < limit) {
            val read = read(buffer, 0, minOf(buffer.size, limit - out.size()))
            if (read < 0) break
            out.write(buffer, 0, read)
        }
        return out.toByteArray()
    }

    private companion object {
        const val MAX_RECORDS = 16
        const val MAX_TRACE_BYTES = 256 * 1024
        const val BUFFER_BYTES = 8 * 1024
    }
}
