package app.framewell.ui.grade

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.render.visual.ColorNative

private val CURVE_SIZE = 240.dp
private val TOUCH_SLOP = 24.dp
private val CURVE_STROKE = 2.dp
private val GUIDE_STROKE = 1.dp
private val POINT_RADIUS = 5.dp

@Composable
fun ColorCurveEditor(curve: List<List<Float>>, onCommit: (List<List<Float>>) -> Unit, modifier: Modifier = Modifier) {
    val touchSlopPx = with(LocalDensity.current) { TOUCH_SLOP.toPx() }
    val commit by rememberUpdatedState(onCommit)
    val draft = remember(curve) { mutableStateOf(curve.toCurvePoints()) }
    val canvas = remember { mutableStateOf(Size.Zero) }
    val points = draft.value
    val lut = remember(points) { points.toCurveModel().takeIf { it.isNotEmpty() }?.let(ColorNative::curve) }
    val colors = MaterialTheme.colorScheme
    val description = stringResource(R.string.grade_curve)
    val onEdited = { commit(draft.value.toCurveModel()) }
    Canvas(
        modifier = modifier
            .size(CURVE_SIZE)
            .onSizeChanged { canvas.value = Size(it.width.toFloat(), it.height.toFloat()) }
            .semantics { contentDescription = description }
            .curveTapGestures(curve, draft, canvas, touchSlopPx, onEdited)
            .curveDragGestures(curve, draft, canvas, touchSlopPx, onEdited),
    ) {
        drawCurve(points, lut, colors.primary, colors.outline, colors.surfaceContainerHighest)
    }
}

private fun DrawScope.drawCurve(points: List<CurvePoint>, lut: FloatArray?, line: Color, guide: Color, background: Color) {
    if (size.width <= 0f || size.height <= 0f) return
    drawRect(background)
    drawLine(guide, size.toPixel(CurvePoint(0f, 0f)), size.toPixel(CurvePoint(1f, 1f)), GUIDE_STROKE.toPx())
    if (lut != null) {
        val path = Path()
        lut.forEachIndexed { index, value ->
            val point = size.toPixel(CurvePoint(index / (lut.size - 1f), value))
            if (index == 0) path.moveTo(point.x, point.y) else path.lineTo(point.x, point.y)
        }
        drawPath(path, line, style = Stroke(width = CURVE_STROKE.toPx()))
    }
    points.forEach { drawCircle(line, POINT_RADIUS.toPx(), size.toPixel(it)) }
}
