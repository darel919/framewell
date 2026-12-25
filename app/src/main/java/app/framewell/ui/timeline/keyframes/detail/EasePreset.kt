package app.framewell.ui.timeline.keyframes.detail

import androidx.annotation.StringRes
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.Keyframe
import app.framewell.ui.timeline.keyframes.EaseHandles
import app.framewell.ui.timeline.keyframes.KEYFRAME_TOUCH
import app.framewell.ui.timeline.keyframes.holds
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive

private val TILE_CORNER = 8.dp
private val CURVE_SIZE = 24.dp
private val CURVE_STROKE = 2.dp

internal enum class EasePreset(@StringRes val label: Int, val handles: EaseHandles?) {
    Linear(R.string.keyframe_ease_linear, EaseHandles.Linear),
    EaseIn(R.string.keyframes_ease_in, EaseHandles.EaseIn),
    EaseOut(R.string.keyframes_ease_out, EaseHandles.EaseOut),
    EaseInOut(R.string.keyframes_ease_in_out, EaseHandles.EaseInOut),
    Hold(R.string.keyframes_ease_hold, null),
    ;

    companion object {
        fun of(segment: Keyframe, handles: EaseHandles): EasePreset? =
            if (segment.holds()) Hold else entries.firstOrNull { it.handles == handles }
    }
}

internal fun EasePreset.toCorePreset(): JsonElement = JsonPrimitive(name)

@Composable
internal fun EasePresetRow(active: EasePreset?, onSelect: (EasePreset) -> Unit) {
    Row(
        modifier = Modifier.horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        EasePreset.entries.forEach { preset ->
            EasePresetTile(
                preset = preset,
                isSelected = preset == active,
                onClick = { if (preset != active) onSelect(preset) },
            )
        }
    }
}

@Composable
private fun EasePresetTile(preset: EasePreset, isSelected: Boolean, onClick: () -> Unit) {
    val label = stringResource(preset.label)
    val colors = MaterialTheme.colorScheme
    val background = if (isSelected) colors.primaryContainer else colors.surfaceVariant
    val ink = if (isSelected) colors.onPrimaryContainer else colors.onSurfaceVariant
    Box(
        modifier = Modifier
            .sizeIn(minWidth = KEYFRAME_TOUCH, minHeight = KEYFRAME_TOUCH)
            .clip(RoundedCornerShape(TILE_CORNER))
            .background(background)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics {
                contentDescription = label
                selected = isSelected
            },
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.size(CURVE_SIZE)) { drawCurve(preset.handles, ink) }
    }
}

private fun DrawScope.drawCurve(handles: EaseHandles?, color: Color) {
    drawPath(curvePath(handles, size.width, size.height), color, style = Stroke(width = CURVE_STROKE.toPx()))
}

private fun curvePath(handles: EaseHandles?, width: Float, height: Float): Path = Path().apply {
    moveTo(0f, height)
    if (handles == null) {
        lineTo(width, height)
        lineTo(width, 0f)
    } else {
        cubicTo(
            handles.outX * width,
            (1f - handles.outY) * height,
            handles.inX * width,
            (1f - handles.inY) * height,
            width,
            0f,
        )
    }
}
