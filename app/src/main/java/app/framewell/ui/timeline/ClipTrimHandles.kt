package app.framewell.ui.timeline

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.framewell.engine.Edge
import app.framewell.model.Clip

private val TRIM_TOUCH_WIDTH: Dp = 48.dp
private val TRIM_HANDLE_WIDTH: Dp = 12.dp
private val TRIM_GRIP_WIDTH: Dp = 3.dp
private val TRIM_INSIDE_MIN_WIDTH: Dp = TRIM_TOUCH_WIDTH * 3
private const val GRIP_FRACTION = 0.5f

internal enum class TrimPlacement { Inside, Outside, None }

internal fun trimPlacement(widthDp: Dp, selected: Boolean, editable: Boolean): TrimPlacement = when {
    !editable -> TrimPlacement.None
    widthDp >= TRIM_INSIDE_MIN_WIDTH -> TrimPlacement.Inside
    selected -> TrimPlacement.Outside
    else -> TrimPlacement.None
}

@Composable
internal fun BoxScope.ClipTrimHandles(
    clip: Clip,
    placement: TrimPlacement,
    rowIndex: Int,
    geometry: TrackGeometry,
    drags: ClipDragController,
) {
    TrimHandle(Edge.start, placement, clip, rowIndex, geometry, drags)
    TrimHandle(Edge.end, placement, clip, rowIndex, geometry, drags)
}

@Composable
private fun BoxScope.TrimHandle(
    edge: Edge,
    placement: TrimPlacement,
    clip: Clip,
    rowIndex: Int,
    geometry: TrackGeometry,
    drags: ClipDragController,
) {
    val grip = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.4f)
    val outside = placement == TrimPlacement.Outside
    val alignment = if (edge == Edge.start) Alignment.CenterStart else Alignment.CenterEnd
    Box(
        modifier = Modifier
            .align(alignment)
            .offset(x = outsideShift(edge, outside))
            .fillMaxHeight()
            .width(TRIM_TOUCH_WIDTH)
            .trimGestures(
                onBegin = { drags.beginTrim(clip, edge, rowIndex, geometry) },
                onDelta = { dx -> drags.drag(dx, 0f) },
                onEnd = drags::finish,
                onCancel = drags::cancel,
            ),
    ) {
        Box(
            modifier = Modifier
                .align(gripAlignment(edge, outside))
                .fillMaxHeight()
                .width(TRIM_HANDLE_WIDTH),
        ) {
            Box(
                modifier = Modifier
                    .align(Alignment.Center)
                    .width(TRIM_GRIP_WIDTH)
                    .fillMaxHeight(GRIP_FRACTION)
                    .background(grip, CircleShape),
            )
        }
    }
}

private fun outsideShift(edge: Edge, outside: Boolean): Dp = when {
    !outside -> 0.dp
    edge == Edge.start -> 0.dp - TRIM_TOUCH_WIDTH
    else -> TRIM_TOUCH_WIDTH
}

private fun gripAlignment(edge: Edge, outside: Boolean): Alignment {
    val towardStart = (edge == Edge.start) != outside
    return if (towardStart) Alignment.CenterStart else Alignment.CenterEnd
}
