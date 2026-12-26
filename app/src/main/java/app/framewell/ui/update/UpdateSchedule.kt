package app.framewell.ui.update

import android.content.Context

private const val CHECK_INTERVAL_MS = 24L * 60 * 60 * 1000

internal fun isCheckDue(lastCheckMs: Long, nowMs: Long): Boolean =
    nowMs < lastCheckMs || nowMs - lastCheckMs >= CHECK_INTERVAL_MS

internal class UpdateSchedule(context: Context) {
    private val preferences = context.applicationContext.getSharedPreferences(FILE_NAME, Context.MODE_PRIVATE)

    fun isDue(nowMs: Long): Boolean = isCheckDue(preferences.getLong(KEY_LAST_CHECK, 0L), nowMs)

    fun markChecked(nowMs: Long) {
        preferences.edit().putLong(KEY_LAST_CHECK, nowMs).apply()
    }

    private companion object {
        const val FILE_NAME = "update_schedule"
        const val KEY_LAST_CHECK = "last_check_ms"
    }
}
