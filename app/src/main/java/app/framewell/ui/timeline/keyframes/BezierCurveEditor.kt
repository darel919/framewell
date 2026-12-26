package app.framewell.ui.timeline.keyframes

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.ui.controls.MIN_TOUCH_TARGET

private const val CURVE_ASPECT = 1.6f
private val CURVE_WIDTH = 240.dp
private const val Y_MIN = -0.5f
private const val Y_MAX = 1.5f
private val HANDLE_RADIUS = 6.dp
private val TOUCH_SLOP = 24.dp
private val CURVE_STROKE = 2.dp
private val GUIDE_STROKE = 1.dp

private enum class EaseHandle { Out, In }

@Composable
fun BezierCurveEditor(handles: EaseHandles, onCommit: (EaseHandles) -> Unit, modifier: Modifier = Modifier) {
    val touchSlopPx = with(LocalDensity.current) { TOUCH_SLOP.toPx() }
    val commit by rememberUpdatedState(onCommit)
    var draft by remember(handles) { mutableStateOf(handles) }
    var canvas by remember { mutableStateOf(Size.Zero) }
    val colors = MaterialTheme.colorScheme
    val description = stringResource(R.string.keyframe_ease_curve)
    Canvas(
        modifier = modifier
            .width(CURVE_WIDTH)
            .aspectRatio(CURVE_ASPECT)
            .onSizeChanged { canvas = Size(it.width.toFloat(), it.height.toFloat()) }
            .semantics { contentDescription = description }
            .heightIn(min = MIN_TOUCH_TARGET)
            .pointerInput(handles) {
                var active: EaseHandle? = null
                var point = Offset.Zero
                detectDragGestures(
                    onDragStart = { start ->
                        active = nearestHandle(draft, canvas, start, touchSlopPx)
                        point = active?.let { canvas.toPixel(draft.controlPoint(it)) } ?: Offset.Zero
                    },
                    onDrag = { change, amount ->
                        val handle = active ?: return@detectDragGestures
                        change.consume()
                        point += amount
                        draft = draft.moved(handle, canvas.toCurve(point))
                    },
                    onDragEnd = {
                        if (active != null) commit(draft)
                        active = null
                    },
                    onDragCancel = {
                        active = null
                        draft = handles
                    },
                )
            },
    ) {
        drawEase(draft, colors.primary, colors.outline, colors.surfaceContainerHighest)
    }
}

private fun EaseHandles.controlPoint(handle: EaseHandle): Offset = when (handle) {
    EaseHandle.Out -> Offset(outX, outY)
    EaseHandle.In -> Offset(inX, inY)
}

private fun EaseHandles.moved(handle: EaseHandle, curve: Offset): EaseHandles = when (handle) {
    EaseHandle.Out -> copy(outX = curve.x, outY = curve.y)
    EaseHandle.In -> copy(inX = curve.x, inY = curve.y)
}

private fun Size.toPixel(curve: Offset): Offset = Offset(
    x = curve.x * width,
    y = (Y_MAX - curve.y) / (Y_MAX - Y_MIN) * height,
)

private fun Size.toCurve(pixel: Offset): Offset = Offset(
    x = (pixel.x / width).coerceIn(0f, 1f),
    y = (Y_MAX - pixel.y / height * (Y_MAX - Y_MIN)).coerceIn(Y_MIN, Y_MAX),
)

private fun nearestHandle(handles: EaseHandles, canvas: Size, touch: Offset, slopPx: Float): EaseHandle? {
    if (canvas.width <= 0f) return null
    return EaseHandle.entries
        .map { handle -> handle to (canvas.toPixel(handles.controlPoint(handle)) - touch).getDistance() }
        .minByOrNull { it.second }
        ?.takeIf { it.second <= slopPx }
        ?.first
}

private fun DrawScope.drawEase(handles: EaseHandles, curve: Color, guide: Color, background: Color) {
    if (size.width <= 0f) return
    drawRect(background)
    val start = size.toPixel(Offset.Zero)
    val end = size.toPixel(Offset(1f, 1f))
    val outPoint = size.toPixel(handles.controlPoint(EaseHandle.Out))
    val inPoint = size.toPixel(handles.controlPoint(EaseHandle.In))
    val guideStroke = GUIDE_STROKE.toPx()
    drawLine(guide, start, outPoint, guideStroke)
    drawLine(guide, end, inPoint, guideStroke)
    val path = Path().apply {
        moveTo(start.x, start.y)
        cubicTo(outPoint.x, outPoint.y, inPoint.x, inPoint.y, end.x, end.y)
    }
    drawPath(path, curve, style = Stroke(width = CURVE_STROKE.toPx()))
    drawCircle(curve, HANDLE_RADIUS.toPx(), outPoint)
    drawCircle(curve, HANDLE_RADIUS.toPx(), inPoint)
}
