package app.framewell.render.visual

import android.os.SystemClock
import android.util.Log

internal class EffectPassLog(private val clipId: String, private val stageId: String) {
    private var started = false
    private var frames = 0
    private var windowStartMs = 0L

    fun frameDrawn() {
        val now = SystemClock.elapsedRealtime()
        if (!started) {
            started = true
            windowStartMs = now
            Log.i(TAG, "Effect pass started: clip=$clipId stage=$stageId")
        }
        frames++
        val elapsedMs = now - windowStartMs
        if (elapsedMs < REPORT_INTERVAL_MS) return
        Log.i(TAG, "Effect pass drawn: clip=$clipId stage=$stageId frames=$frames elapsedMs=$elapsedMs")
        frames = 0
        windowStartMs = now
    }

    private companion object {
        const val TAG = "EffectPass"
        const val REPORT_INTERVAL_MS = 1_000L
    }
}
