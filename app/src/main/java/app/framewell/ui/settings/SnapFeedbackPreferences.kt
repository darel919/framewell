package app.framewell.ui.settings

import android.content.Context

class SnapFeedbackPreferences(context: Context) {
    private val preferences = context.applicationContext.getSharedPreferences(FILE_NAME, Context.MODE_PRIVATE)

    var enabled: Boolean
        get() = preferences.getBoolean(KEY_ENABLED, true)
        set(value) {
            preferences.edit().putBoolean(KEY_ENABLED, value).apply()
        }

    private companion object {
        const val FILE_NAME = "timeline_settings"
        const val KEY_ENABLED = "snap_tick_enabled"
    }
}
