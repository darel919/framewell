package app.framewell.ui.theme

import android.content.Context

class ThemePreferences(context: Context) {
    private val preferences = context.applicationContext.getSharedPreferences(FILE_NAME, Context.MODE_PRIVATE)

    var mode: ThemeMode
        get() = ThemeMode.entries.firstOrNull { it.name == preferences.getString(KEY_MODE, null) } ?: ThemeMode.SYSTEM
        set(value) = preferences.edit().putString(KEY_MODE, value.name).apply()

    private companion object {
        const val FILE_NAME = "theme"
        const val KEY_MODE = "mode"
    }
}
