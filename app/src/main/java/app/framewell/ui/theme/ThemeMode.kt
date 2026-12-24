package app.framewell.ui.theme

import android.app.UiModeManager
import androidx.annotation.StringRes
import app.framewell.R

enum class ThemeMode(@StringRes val labelRes: Int, val nightMode: Int) {
    SYSTEM(R.string.theme_follow_system, UiModeManager.MODE_NIGHT_AUTO),
    LIGHT(R.string.theme_light, UiModeManager.MODE_NIGHT_NO),
    DARK(R.string.theme_dark_oled, UiModeManager.MODE_NIGHT_YES),
}