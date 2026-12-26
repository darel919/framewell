package app.framewell.ui.timeline

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.model.Project
import app.framewell.ui.controls.MIN_TOUCH_TARGET
import app.framewell.ui.viewer.PreviewViewModel
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import kotlin.math.roundToInt

private val PLAYHEAD_WIDTH: Dp = 2.dp

@Composable
fun TimelineBody(
    project: Project,
    selectedTrackId: String?,
    preview: PreviewViewModel,
    ts: TimelineState,
    actions: TimelineActions,
    drags: ClipDragController,
    modifier: Modifier = Modifier,
) {
    val vertical = rememberScrollState()
    val playhead = preview.positionUs.collectAsStateWithLifecycle()
    val contentWidth = with(LocalDensity.current) { ts.contentWidthPx(project.durationUs).toDp() }
    Row(modifier.fillMaxSize()) {
        TrackHeaders(project, selectedTrackId, playhead, actions, vertical)
        Box(
            modifier = Modifier
                .weight(1f)
                .fillMaxHeight()
                .clipToBounds()
                .onSizeChanged { ts.updateViewport(it.width) }
                .pinchZoom(ts),
        ) {
            Column(Modifier.fillMaxSize()) {
                RulerArea(project, ts, actions, contentWidth)
                Box(Modifier.weight(1f).fillMaxWidth().clipToBounds().horizontalScroll(ts.scroll)) {
                    TrackRows(project, selectedTrackId, ts, drags, actions, vertical, contentWidth)
                }
            }
            RangeOverlay(ts)
            PlayheadLine(ts)
        }
    }
}

@Composable
private fun TrackRows(
    project: Project,
    selectedTrackId: String?,
    ts: TimelineState,
    drags: ClipDragController,
    actions: TimelineActions,
    vertical: ScrollState,
    contentWidth: Dp,
) {
    val geometry = rememberTrackGeometry(project.displayTracks)
    val scope = rememberCoroutineScope()
    Column(
        Modifier
            .width(contentWidth)
            .fillMaxHeight()
            .verticalScroll(vertical)
            .applyPendingScroll(ts, scope),
    ) {
        project.displayTracks.forEachIndexed { index, track ->
            TrackRow(track, index, track.id == selectedTrackId, project, ts, geometry, drags, actions)
        }
    }
}

@Composable
private fun TrackHeaders(
    project: Project,
    selectedTrackId: String?,
    playhead: State<Long>,
    actions: TimelineActions,
    vertical: ScrollState,
) {
    Column(Modifier.fillMaxHeight()) {
        Spacer(Modifier.height(RULER_HEIGHT + MARKER_ROW_HEIGHT))
        Column(Modifier.weight(1f).verticalScroll(vertical)) {
            project.displayTracks.forEach { track ->
                TrackHeader(track, project, playhead, track.id == selectedTrackId, actions)
            }
        }
    }
}

@Composable
private fun RulerArea(project: Project, ts: TimelineState, actions: TimelineActions, contentWidth: Dp) {
    Box(Modifier.fillMaxWidth().height(RULER_HEIGHT + MARKER_ROW_HEIGHT).clipToBounds()) {
        Column(Modifier.width(contentWidth).offset { IntOffset(-ts.scroll.value, 0) }) {
            TimelineRuler(ts, actions, contentWidth)
            MarkerRow(project, ts, actions, contentWidth)
        }
    }
}

@Composable
private fun PlayheadLine(ts: TimelineState) {
    Box(
        Modifier
            .offset { IntOffset(((ts.viewportPx - PLAYHEAD_WIDTH.toPx()) / 2f).roundToInt(), 0) }
            .width(PLAYHEAD_WIDTH)
            .fillMaxHeight()
            .background(MaterialTheme.colorScheme.primary),
    )
}

private fun Modifier.pinchZoom(ts: TimelineState): Modifier = heightIn(min = MIN_TOUCH_TARGET).pointerInput(ts) {
    awaitEachGesture {
        awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
        var previousSpan = 0f
        do {
            val event = awaitPointerEvent(PointerEventPass.Initial)
            val pressed = event.changes.filter { it.pressed }
            previousSpan = if (pressed.size == 2) {
                event.changes.forEach { it.consume() }
                pinchStep(ts, pressed[0].position, pressed[1].position, previousSpan)
            } else {
                0f
            }
        } while (event.changes.any { it.pressed })
    }
}

private fun pinchStep(ts: TimelineState, first: Offset, second: Offset, previousSpan: Float): Float {
    val span = (first - second).getDistance()
    if (previousSpan > 0f && span > 0f) {
        ts.zoomAroundCentre(span / previousSpan)
    }
    return span
}

private fun Modifier.applyPendingScroll(ts: TimelineState, scope: CoroutineScope): Modifier = onPlaced {
    ts.takePendingScroll()?.let { target -> scope.launch { ts.scrollProgrammatically(target) } }
}
