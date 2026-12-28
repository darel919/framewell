package app.framewell.editor

import android.content.Context
import app.framewell.model.NewVisualClipSize

class NewVisualClipSizePreferences(context: Context) {
    private val preferences = context.applicationContext.getSharedPreferences(FILE_NAME, Context.MODE_PRIVATE)

    var size: NewVisualClipSize
        get() = when (preferences.getString(KEY_SIZE, null)) {
            NewVisualClipSize.blurredBackground.name -> NewVisualClipSize.blurredBackground
            NewVisualClipSize.fillFrame.name -> NewVisualClipSize.fillFrame
            NewVisualClipSize.originalSize.name -> NewVisualClipSize.originalSize
            else -> NewVisualClipSize.fit
        }
        set(value) {
            preferences.edit().putString(KEY_SIZE, value.name).apply()
        }

    private companion object {
        const val FILE_NAME = "timeline_settings"
        const val KEY_SIZE = "new_visual_clip_size"
    }
}
