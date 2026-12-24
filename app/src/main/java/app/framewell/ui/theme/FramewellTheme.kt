package app.framewell.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

private val FramewellDark = darkColorScheme(
    primary = Color(0xFF8AB4F8),
    onPrimary = Color(0xFF0B2545),
    primaryContainer = Color(0xFF1E3A5F),
    onPrimaryContainer = Color(0xFFD6E4FF),
    secondary = Color(0xFFB8C7E0),
    onSecondary = Color(0xFF1B2634),
    secondaryContainer = Color(0xFF2A3644),
    onSecondaryContainer = Color(0xFFD4DEEE),
    tertiary = Color(0xFFF2C88B),
    onTertiary = Color(0xFF3F2A05),
    tertiaryContainer = Color(0xFF5A4116),
    onTertiaryContainer = Color(0xFFFFDEAE),
    error = Color(0xFFFFB4AB),
    onError = Color(0xFF690005),
    errorContainer = Color(0xFF5C1A17),
    onErrorContainer = Color(0xFFFFDAD6),
    background = Color(0xFF111214),
    onBackground = Color(0xFFE3E5E8),
    surface = Color(0xFF1A1C20),
    onSurface = Color(0xFFE3E5E8),
    surfaceVariant = Color(0xFF2A2D33),
    onSurfaceVariant = Color(0xFFC4C7CC),
    outline = Color(0xFF8E9197),
    outlineVariant = Color(0xFF44474E),
)

@Composable
fun FramewellTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = FramewellDark, content = content)
}
