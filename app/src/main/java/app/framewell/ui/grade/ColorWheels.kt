package app.framewell.ui.grade

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.ColorGrade
import app.framewell.ui.viewer.ParamSlider
import app.framewell.ui.viewer.formatDecimal
import kotlin.math.min

private val DISC_SIZE = 96.dp
private val MARKER_RADIUS = 5.dp
private val RING_STROKE = 1.dp
private val HUE_COLORS = listOf(Color.Red, Color.Yellow, Color.Green, Color.Cyan, Color.Blue, Color.Magenta, Color.Red)
private const val DISC_ALPHA = 0.35f
private const val MASTER_RANGE = 1f

@Composable
fun ColorWheels(grade: ColorGrade, onEdit: ((ColorGrade) -> ColorGrade) -> Unit) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        WheelControl(
            label = stringResource(R.string.grade_lift),
            tint = additiveTint(grade.lift),
            onCommit = { next -> onEdit { it.copy(lift = additiveValues(next)) } },
            modifier = Modifier.weight(1f),
        )
        WheelControl(
            label = stringResource(R.string.grade_gamma),
            tint = multiplicativeTint(grade.gamma),
            onCommit = { next -> onEdit { it.copy(gamma = multiplicativeValues(next)) } },
            modifier = Modifier.weight(1f),
        )
        WheelControl(
            label = stringResource(R.string.grade_gain),
            tint = multiplicativeTint(grade.gain),
            onCommit = { next -> onEdit { it.copy(gain = multiplicativeValues(next)) } },
            modifier = Modifier.weight(1f),
        )
    }
}

@Composable
private fun WheelControl(label: String, tint: WheelTint, onCommit: (WheelTint) -> Unit, modifier: Modifier) {
    Column(modifier, horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(label, style = MaterialTheme.typography.labelLarge)
        ColorDisc(
            label = label,
            x = tint.x,
            y = tint.y,
            onMove = { x, y -> onCommit(tint.copy(x = x, y = y)) },
        )
        ParamSlider(
            label = stringResource(R.string.grade_master),
            value = tint.master,
            range = -MASTER_RANGE..MASTER_RANGE,
            format = ::formatDecimal,
            onCommit = { onCommit(tint.copy(master = it)) },
        )
        TextButton(onClick = { onCommit(WheelTint.Neutral) }) {
            Text(stringResource(R.string.grade_reset))
        }
    }
}

@Composable
private fun ColorDisc(label: String, x: Float, y: Float, onMove: (Float, Float) -> Unit) {
    var draft by remember(x, y) { mutableStateOf(Offset(x, y)) }
    var canvas by remember { mutableStateOf(Size.Zero) }
    val commit by rememberUpdatedState(onMove)
    val marker = MaterialTheme.colorScheme.onSurface
    val outline = MaterialTheme.colorScheme.outline
    Canvas(
        modifier = Modifier
            .size(DISC_SIZE)
            .onSizeChanged { canvas = Size(it.width.toFloat(), it.height.toFloat()) }
            .discSemantics(label, x, y, onMove)
            .pointerInput(Unit) {
                detectDragGestures(
                    onDragStart = { start -> draft = discPoint(start, canvas) },
                    onDrag = { change, _ ->
                        change.consume()
                        draft = discPoint(change.position, canvas)
                    },
                    onDragEnd = { commit(draft.x, draft.y) },
                )
            },
    ) {
        drawDisc(draft, marker, outline)
    }
}

private fun discPoint(position: Offset, canvas: Size): Offset {
    val radius = min(canvas.width, canvas.height) / 2f
    if (radius <= 0f) return Offset.Zero
    return clampToDisc(
        Offset(
            x = (position.x - canvas.width / 2f) / radius,
            y = -(position.y - canvas.height / 2f) / radius,
        ),
    )
}

internal fun clampToDisc(point: Offset): Offset {
    val length = point.getDistance()
    return if (length > 1f) point / length else point
}

private fun DrawScope.drawDisc(point: Offset, marker: Color, outline: Color) {
    val radius = min(size.width, size.height) / 2f
    val center = Offset(size.width / 2f, size.height / 2f)
    drawCircle(
        brush = Brush.sweepGradient(HUE_COLORS, center),
        radius = radius,
        center = center,
        alpha = DISC_ALPHA,
    )
    drawCircle(color = outline, radius = radius, center = center, style = Stroke(width = RING_STROKE.toPx()))
    drawCircle(color = marker, radius = MARKER_RADIUS.toPx(), center = center + Offset(point.x, -point.y) * radius)
}
