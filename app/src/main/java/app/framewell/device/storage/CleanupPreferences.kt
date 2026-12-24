package app.framewell.device.storage

import android.content.Context

class CleanupPreferences(context: Context) {
    private val preferences = context.applicationContext.getSharedPreferences(FILE_NAME, Context.MODE_PRIVATE)

    var unusedDays: Int
        get() = preferences.getInt(KEY_UNUSED_DAYS, DEFAULT_UNUSED_DAYS)
        set(value) = preferences.edit().putInt(KEY_UNUSED_DAYS, value).apply()

    companion object {
        val CHOICES: List<Int> = listOf(1, 3, 7, 14, 30)
        private const val DEFAULT_UNUSED_DAYS = 7
        private const val FILE_NAME = "cleanup"
        private const val KEY_UNUSED_DAYS = "unused_days"
    }
}
