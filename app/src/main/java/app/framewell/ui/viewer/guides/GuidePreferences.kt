package app.framewell.ui.viewer.guides

import android.content.Context

class GuidePreferences(context: Context) {
    private val preferences = context.applicationContext.getSharedPreferences(FILE_NAME, Context.MODE_PRIVATE)

    var settings: GuideSettings
        get() = GuideSettings(
            safeZone = SafeZone.entries.firstOrNull { it.name == preferences.getString(KEY_SAFE_ZONE, null) } ?: SafeZone.None,
            centerGuides = preferences.getBoolean(KEY_CENTER, false),
            captionSafe = preferences.getBoolean(KEY_CAPTION_SAFE, false),
            coverCrop = preferences.getBoolean(KEY_COVER_CROP, false),
        )
        set(value) {
            preferences.edit()
                .putString(KEY_SAFE_ZONE, value.safeZone.name)
                .putBoolean(KEY_CENTER, value.centerGuides)
                .putBoolean(KEY_CAPTION_SAFE, value.captionSafe)
                .putBoolean(KEY_COVER_CROP, value.coverCrop)
                .apply()
        }

    private companion object {
        const val FILE_NAME = "monitor_guides"
        const val KEY_SAFE_ZONE = "safe_zone"
        const val KEY_CENTER = "center"
        const val KEY_CAPTION_SAFE = "caption_safe"
        const val KEY_COVER_CROP = "cover_crop"
    }
}
