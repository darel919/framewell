package app.framewell.export

import android.content.Context
import android.os.PowerManager

internal class WakeLockGuard(context: Context) {
    private val lock = context.getSystemService(PowerManager::class.java)
        .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "framewell:export")
        .apply { setReferenceCounted(false) }

    fun hold() {
        lock.acquire(HOLD_MILLIS)
    }

    fun release() {
        if (lock.isHeld) lock.release()
    }

    private companion object {
        const val HOLD_MILLIS = 10 * 60_000L
    }
}
