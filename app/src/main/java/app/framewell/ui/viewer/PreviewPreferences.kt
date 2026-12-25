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

    private companion object {
        const val FILE_NAME = "preview_settings"
        const val KEY_FRAME_RATE = "preview_frame_rate"
    }
}
