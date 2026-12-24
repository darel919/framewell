package app.framewell.ui.grade

import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.runtime.MutableState
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.input.pointer.pointerInput

internal fun Modifier.curveTapGestures(
    curve: List<List<Float>>,
    draft: MutableState<List<CurvePoint>>,
    canvas: MutableState<Size>,
    slopPx: Float,
    onCommit: () -> Unit,
): Modifier = pointerInput(curve) {
    detectTapGestures(
        onTap = { at ->
            val size = canvas.value
            if (size.width <= 0f || nearestPoint(draft.value, size, at, slopPx) != null) return@detectTapGestures
            val target = size.toCurve(at)
            draft.value = draft.value.withPoint(target.x, target.y)
            onCommit()
        },
        onLongPress = { at ->
            val points = draft.value
            val hit = nearestPoint(points, canvas.value, at, slopPx) ?: return@detectTapGestures
            if (!points.isInterior(hit)) return@detectTapGestures
            draft.value = points.removed(hit)
            onCommit()
        },
    )
}

internal fun Modifier.curveDragGestures(
    curve: List<List<Float>>,
    draft: MutableState<List<CurvePoint>>,
    canvas: MutableState<Size>,
    slopPx: Float,
    onCommit: () -> Unit,
): Modifier = pointerInput(curve) {
    var active: Int? = null
    var point = Offset.Zero
    detectDragGestures(
        onDragStart = { start ->
            active = nearestPoint(draft.value, canvas.value, start, slopPx)
            point = active?.let { canvas.value.toPixel(draft.value[it]) } ?: Offset.Zero
        },
        onDrag = { change, amount ->
            val index = active ?: return@detectDragGestures
            change.consume()
            point += amount
            val target = canvas.value.toCurve(point)
            draft.value = draft.value.moved(index, target.x, target.y)
        },
        onDragEnd = {
            if (active != null) onCommit()
            active = null
        },
        onDragCancel = { active = null },
    )
}
