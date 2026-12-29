package app.framewell.playback

import android.os.Handler
import android.os.Looper

internal class RepeatingTask(
    looper: Looper,
    private val intervalMs: Long,
    private val action: () -> Unit,
) {
    private val handler = Handler(looper)
    private val tick: Runnable = object : Runnable {
        override fun run() {
            handler.postDelayed(this, intervalMs)
            action()
        }
    }

    fun start() {
        handler.removeCallbacks(tick)
        handler.postDelayed(tick, intervalMs)
    }

    fun stop() {
        handler.removeCallbacks(tick)
    }
}
