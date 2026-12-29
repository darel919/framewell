package app.framewell.ui.viewer

import android.view.Window
import android.view.WindowManager
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import app.framewell.ui.settings.TheatreBrightnessPreferences

@Composable
internal fun TheatreBrightness() {
    val context = LocalContext.current.applicationContext
    val enabled = remember(context) { TheatreBrightnessPreferences(context).enabled }
    val window = LocalActivity.current?.window ?: return
    DisposableEffect(window, enabled) {
        val initial = window.attributes.screenBrightness
        if (enabled) window.setBrightness(WindowManager.LayoutParams.BRIGHTNESS_OVERRIDE_FULL)
        onDispose { if (enabled) window.setBrightness(initial) }
    }
}

private fun Window.setBrightness(brightness: Float) {
    attributes = attributes.apply { screenBrightness = brightness }
}
