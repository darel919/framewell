package app.framewell.ui.viewer

import androidx.compose.foundation.Canvas
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Size

internal const val SILENCE_DB = -120f
private const val FLOOR_DB = -60f
private const val WARN_DB = -12f
private const val HOT_DB = -3f

fun meterFraction(levelDb: Float): Float = ((levelDb - FLOOR_DB) / -FLOOR_DB).coerceIn(0f, 1f)

@Composable
fun MeterBar(levelDb: Float, modifier: Modifier = Modifier) {
    val background = MaterialTheme.colorScheme.surfaceVariant
    val fill = when {
        levelDb >= HOT_DB -> MaterialTheme.colorScheme.error
        levelDb >= WARN_DB -> MaterialTheme.colorScheme.tertiary
        else -> MaterialTheme.colorScheme.primary
    }
    val fraction = meterFraction(levelDb)
    Canvas(modifier) {
        val corner = CornerRadius(size.height / 2f)
        drawRoundRect(color = background, cornerRadius = corner)
        drawRoundRect(
            color = fill,
            size = Size(size.width * fraction, size.height),
            cornerRadius = corner,
        )
    }
}
