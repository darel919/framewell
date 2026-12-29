package app.framewell.ui.viewer

import androidx.compose.foundation.Canvas
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.framewell.R

internal const val SILENCE_DB = -120f
private const val FLOOR_DB = -60f
private const val WARN_DB = -12f
private const val HOT_DB = -3f
private val HATCH_STEP = 4.dp
private val HATCH_STROKE = 1.dp

private enum class MeterLevel { normal, warn, hot }

fun meterFraction(levelDb: Float): Float = ((levelDb - FLOOR_DB) / -FLOOR_DB).coerceIn(0f, 1f)

private fun meterLevel(levelDb: Float): MeterLevel = when {
    levelDb >= HOT_DB -> MeterLevel.hot
    levelDb >= WARN_DB -> MeterLevel.warn
    else -> MeterLevel.normal
}

private fun meterLevelLabelRes(level: MeterLevel): Int = when (level) {
    MeterLevel.hot -> R.string.mix_meter_level_hot
    MeterLevel.warn -> R.string.mix_meter_level_warn
    MeterLevel.normal -> R.string.mix_meter_level_normal
}

@Composable
fun MeterBar(levelDb: Float, modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    val level = meterLevel(levelDb)
    val fill = when (level) {
        MeterLevel.hot -> colors.error
        MeterLevel.warn -> colors.tertiary
        MeterLevel.normal -> colors.primary
    }
    val description = stringResource(meterLevelLabelRes(level))
    Canvas(modifier.semantics { contentDescription = description }) {
        val corner = CornerRadius(size.height / 2f)
        val filled = Size(size.width * meterFraction(levelDb), size.height)
        drawRoundRect(color = colors.surfaceVariant, cornerRadius = corner)
        drawRoundRect(color = fill, size = filled, cornerRadius = corner)
        if (level == MeterLevel.hot) drawHatch(filled.width, colors.onError)
    }
}

private fun DrawScope.drawHatch(filledWidth: Float, color: Color) {
    val step = HATCH_STEP.toPx()
    val stroke = HATCH_STROKE.toPx()
    clipRect(right = filledWidth) {
        var x = -size.height
        while (x < filledWidth) {
            drawLine(
                color = color,
                start = Offset(x, size.height),
                end = Offset(x + size.height, 0f),
                strokeWidth = stroke,
            )
            x += step
        }
    }
}
