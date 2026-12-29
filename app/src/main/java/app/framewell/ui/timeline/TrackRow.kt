package app.framewell.ui.timeline

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind
import app.framewell.render.timeline.TrackSelection
import app.framewell.ui.controls.MIN_TOUCH_TARGET

@Composable
fun TrackRow(
    track: Track,
    rowIndex: Int,
    selected: Boolean,
    project: Project,
    ts: TimelineState,
    geometry: TrackGeometry,
    drags: ClipDragController,
    actions: TimelineActions,
) {
    val dragGroup = ts.drag?.group.orEmpty()
    val visibleIds by remember(track, ts) {
        derivedStateOf { track.clips.filter { it.overlapsViewport(ts) }.mapTo(HashSet()) { it.id } }
    }
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .height(track.displayHeight())
            .heightIn(min = MIN_TOUCH_TARGET)
            .background(laneColor(track, selected, project))
            .pointerInput(Unit) { detectTapGestures(onTap = { actions.tapBackground() }) },
    ) {
        track.clips.forEach { clip ->
            if (clip.id in dragGroup || clip.id in visibleIds) {
                key(clip.id) {
                    ClipView(clip, track, rowIndex, project, ts, geometry, drags, actions)
                }
            }
        }
    }
}

private fun Clip.overlapsViewport(ts: TimelineState): Boolean =
    ts.usToPx(endUs) >= ts.visibleStartPx() && ts.usToPx(startUs) <= ts.visibleEndPx()

@Composable
private fun laneColor(track: Track, selected: Boolean, project: Project): Color {
    val colors = MaterialTheme.colorScheme
    val lane = when {
        selected -> colors.surfaceContainerHighest
        track.kind == TrackKind.audio -> colors.surfaceContainerLow
        else -> colors.surfaceContainer
    }
    return if (TrackSelection.isInactive(project, track)) lane.copy(alpha = INACTIVE_TRACK_ALPHA) else lane
}
