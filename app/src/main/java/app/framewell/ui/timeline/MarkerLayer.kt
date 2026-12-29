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
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.foundation.layout.offset
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.onLongClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.Dp
import app.framewell.R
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

internal val MARKER_ROW_HEIGHT: Dp = 24.dp
private val MARKER_DOT = 10.dp
private val MARKER_TOUCH: Dp = 48.dp
private const val VISIBLE_MARGIN_PX = 200f

@Composable
fun MarkerRow(project: Project, ts: TimelineState, actions: TimelineActions, width: Dp) {
    val visible by remember(project, ts) {
        derivedStateOf { project.markers.filter { ts.isNearViewport(it.timeUs) } }
    }
    Box(Modifier.width(width).height(MARKER_ROW_HEIGHT)) {
        visible.forEach { marker -> MarkerTag(marker, ts.usToPx(marker.timeUs), actions) }
    }
}

private fun TimelineState.isNearViewport(timeUs: Long): Boolean {
    val x = usToPx(timeUs)
    return x >= visibleStartPx() - VISIBLE_MARGIN_PX && x <= visibleEndPx() + VISIBLE_MARGIN_PX
}

@Composable
private fun MarkerTag(marker: Marker, x: Float, actions: TimelineActions) {
    val color = Color(marker.colorArgb)
    var menuOpen by remember(marker.id) { mutableStateOf(false) }
    val seekLabel = stringResource(R.string.a11y_marker_seek)
    val optionsLabel = stringResource(R.string.a11y_marker_options)
    Box(Modifier.offset { IntOffset(x.roundToInt(), 0) }) {
        Row(
            modifier = Modifier
                .height(MARKER_ROW_HEIGHT)
                .markerActions(seekLabel, optionsLabel, { actions.seek(marker.timeUs) }, { menuOpen = true }),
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
        MarkerTouchTarget(marker, actions, onLongPress = { menuOpen = true })
        MarkerMenu(marker, actions, expanded = menuOpen, onDone = { menuOpen = false })
    }
}

@Composable
private fun MarkerTouchTarget(marker: Marker, actions: TimelineActions, onLongPress: () -> Unit) {
    Box(
        Modifier
            .offset(x = MARKER_DOT / 2 - MARKER_TOUCH / 2, y = -MARKER_TOUCH / 2)
            .size(MARKER_TOUCH)
            .pointerInput(marker.id) {
                detectTapGestures(
                    onTap = { actions.seek(marker.timeUs) },
                    onLongPress = { onLongPress() },
                )
            },
    )
}

private fun Modifier.markerActions(
    seekLabel: String,
    optionsLabel: String,
    onSeek: () -> Unit,
    onOptions: () -> Unit,
): Modifier = semantics(mergeDescendants = true) {
    onClick(label = seekLabel) {
        onSeek()
        true
    }
    onLongClick(label = optionsLabel) {
        onOptions()
        true
    }
}

@Composable
private fun MarkerMenu(marker: Marker, actions: TimelineActions, expanded: Boolean, onDone: () -> Unit) {
    DropdownMenu(expanded = expanded, onDismissRequest = onDone) {
        DropdownMenuItem(
            text = { Text(stringResource(R.string.timeline_marker_recolor)) },
            onClick = {
                actions.recolorMarker(marker)
                onDone()
            },
        )
        DropdownMenuItem(
            text = { Text(stringResource(R.string.timeline_marker_remove)) },
            onClick = {
                actions.removeMarker(marker.id)
                onDone()
            },
        )
    }
}
