package app.framewell.ui.timeline

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.foundation.layout.offset
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.Dp
import app.framewell.model.Marker
import app.framewell.model.Project
import kotlin.math.roundToInt

internal val MARKER_PALETTE: List<Long> = listOf(
    0xFF3B82F6L,
    0xFFEF4444L,
    0xFF22C55EL,
    0xFFEAB308L,
    0xFFA855F7L,
    0xFFF97316L,
)

internal const val BEAT_MARKER_COLOR = 0xFFA855F7L

internal val MARKER_ROW_HEIGHT: Dp = 24.dp
private val MARKER_DOT = 10.dp
private const val VISIBLE_MARGIN_PX = 200f

@Composable
fun MarkerRow(project: Project, ts: TimelineState, actions: TimelineActions, width: Dp) {
    Box(Modifier.width(width).height(MARKER_ROW_HEIGHT)) {
        project.markers.forEach { marker ->
            val x = ts.usToPx(marker.timeUs)
            if (x >= ts.visibleStartPx() - VISIBLE_MARGIN_PX && x <= ts.visibleEndPx() + VISIBLE_MARGIN_PX) {
                MarkerTag(marker, x, actions)
            }
        }
    }
}

@Composable
private fun MarkerTag(marker: Marker, x: Float, actions: TimelineActions) {
    val color = Color(marker.colorArgb)
    Row(
        modifier = Modifier
            .offset { IntOffset(x.roundToInt(), 0) }
            .height(MARKER_ROW_HEIGHT)
            .pointerInput(marker.id) {
                detectTapGestures(
                    onTap = { actions.seek(marker.timeUs) },
                    onLongPress = { actions.removeMarker(marker.id) },
                )
            },
    ) {
        Box(Modifier.size(MARKER_DOT).background(color, CircleShape))
        Text(
            text = marker.name,
            style = MaterialTheme.typography.labelSmall,
            color = color,
            maxLines = 1,
            modifier = Modifier.padding(start = 4.dp),
        )
    }
}
