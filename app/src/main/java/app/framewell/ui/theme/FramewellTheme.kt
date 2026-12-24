package app.framewell.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.lifecycle.viewmodel.compose.viewModel

@Composable
fun FramewellTheme(content: @Composable () -> Unit) {
    val mode = viewModel<ThemeViewModel>().mode
    val dark = when (mode) {
        ThemeMode.SYSTEM -> isSystemInDarkTheme()
        ThemeMode.LIGHT -> false
        ThemeMode.DARK -> true
    }
    SystemBarAppearance(lightBars = !dark)
    MaterialTheme(colorScheme = if (dark) FramewellDark else FramewellLight, content = content)
}
