package app.framewell.ui.viewer

import android.content.Context

class PreviewPreferences(context: Context) {
    private val preferences = context.applicationContext.getSharedPreferences(FILE_NAME, Context.MODE_PRIVATE)

    var previewFrameRate: Float?
        get() = validPreviewRate(preferences.getFloat(KEY_FRAME_RATE, Float.NaN))
        set(value) {
            val editor = preferences.edit()
            if (value == null) editor.remove(KEY_FRAME_RATE) else editor.putFloat(KEY_FRAME_RATE, value)
            editor.apply()
        }

    var experimentalZeroCopy: Boolean
        get() = preferences.getBoolean(KEY_ZERO_COPY, false)
        set(value) = preferences.edit().putBoolean(KEY_ZERO_COPY, value).apply()

    private companion object {
        const val KEY_ZERO_COPY = "experimental_zero_copy"
        const val FILE_NAME = "preview_settings"
        const val KEY_FRAME_RATE = "preview_frame_rate"
    }
}
