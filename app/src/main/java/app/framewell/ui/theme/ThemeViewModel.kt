package app.framewell.ui.theme

import android.app.Application
import android.app.UiModeManager
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel

class ThemeViewModel(application: Application) : AndroidViewModel(application) {
    private val preferences = ThemePreferences(application)

    var mode: ThemeMode by mutableStateOf(preferences.mode)
        private set

    fun select(mode: ThemeMode) {
        this.mode = mode
        preferences.mode = mode
        getApplication<Application>().getSystemService(UiModeManager::class.java).setApplicationNightMode(mode.nightMode)
    }
}
