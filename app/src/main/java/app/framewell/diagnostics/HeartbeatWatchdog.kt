package app.framewell.diagnostics

import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import java.util.concurrent.atomic.AtomicLong
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

internal class HeartbeatWatchdog(private val log: DiagnosticLog, private val scope: CoroutineScope) {
    private val handler = Handler(Looper.getMainLooper())
    private val lastBeat = AtomicLong(0L)
    private var monitor: Job? = null

    private val beat = object : Runnable {
        override fun run() {
            lastBeat.set(SystemClock.uptimeMillis())
            handler.postDelayed(this, BEAT_INTERVAL_MS)
        }
    }

    fun setForeground(foreground: Boolean) {
        if (foreground) start() else stop()
    }

    private fun start() {
        if (monitor != null) return
        lastBeat.set(SystemClock.uptimeMillis())
        handler.post(beat)
        monitor = scope.launch { watch() }
    }

    private fun stop() {
        handler.removeCallbacks(beat)
        monitor?.cancel()
        monitor = null
    }

    private suspend fun watch() {
        var reporting = false
        var lastReportAt = -CAPTURE_COOLDOWN_MS
        while (true) {
            delay(CHECK_INTERVAL_MS)
            val now = SystemClock.uptimeMillis()
            val stalledMs = now - lastBeat.get()
            if (stalledMs < STALL_THRESHOLD_MS) {
                reporting = false
            } else if (!reporting && now - lastReportAt >= CAPTURE_COOLDOWN_MS) {
                reporting = true
                lastReportAt = now
                log.record(LogLevel.WARN, SUBSYSTEM, stallReport(stalledMs))
            }
        }
    }

    private fun stallReport(stalledMs: Long): String =
        "Main thread stalled for $stalledMs ms\n" +
            Looper.getMainLooper().thread.stackTrace.take(MAX_FRAMES).joinToString(separator = "\n") { "    at $it" }

    private companion object {
        const val SUBSYSTEM = "watchdog"
        const val BEAT_INTERVAL_MS = 1_000L
        const val CHECK_INTERVAL_MS = 1_000L
        const val STALL_THRESHOLD_MS = 3_000L
        const val CAPTURE_COOLDOWN_MS = 60_000L
        const val MAX_FRAMES = 30
    }
}
