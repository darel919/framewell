package app.framewell.ui.timeline

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CloudOff
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.engine.Edge
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind
import app.framewell.ui.viewer.formatClock
import kotlin.math.roundToInt

private val ROW_MARGIN: Dp = 3.dp
private val CLIP_CORNER: Dp = 6.dp
private val TRIM_HANDLE_WIDTH: Dp = 12.dp
private val TRIM_TOUCH_WIDTH: Dp = 48.dp
private val TRIM_GRIP_WIDTH: Dp = 3.dp
private const val TRIM_HANDLES_PER_CLIP = 3
private val SELECTED_BORDER: Dp = 2.dp
private val IDLE_BORDER: Dp = 1.dp
private val LABEL_MARGIN: Dp = 4.dp
private val LABEL_CORNER: Dp = 4.dp
private val LABEL_SCRIM: Color = Color.Black.copy(alpha = 0.6f)
private val LABEL_TEXT: Color = Color.White
private const val GRIP_FRACTION = 0.5f

@Composable
fun ClipView(
    clip: Clip,
    track: Track,
    rowIndex: Int,
    project: Project,
    ts: TimelineState,
    geometry: TrackGeometry,
    drags: ClipDragController,
    actions: TimelineActions,
) {
    val media = project.mediaById(clip.mediaId)
    val frame = frameOf(clip, track.id, ts.drag)
    val targetRow = geometry.indexOf(frame.trackId).takeIf { it >= 0 } ?: rowIndex
    val lift = geometry.rowTop(targetRow) - geometry.rowTop(rowIndex)
    val editable = !track.locked
    val widthPx = ts.spanPx(frame.durationUs)
    val widthDp = with(LocalDensity.current) { widthPx.toDp() }
    var menuOpen by remember(clip.id) { mutableStateOf(false) }
    Box(
        modifier = Modifier
            .clipPlacement(ts, frame, lift, track.displayHeight(), widthDp)
            .dimWhenInactive(project, track)
            .clip(RoundedCornerShape(CLIP_CORNER))
            .background(clipColor(clip, track, media))
            .clipBorder(clip.id in ts.selectedIds, MaterialTheme.colorScheme)
            .clipSemantics(clip, editable, actions)
            .clipBodyGestures(
                editable = editable,
                selected = clip.id in ts.selectedIds,
                onTap = { actions.tapClip(clip) },
                onLongPress = { selectForClipActions(clip, ts, actions); menuOpen = true },
                onBegin = { drags.beginMove(clip, rowIndex, geometry, ts.tool) },
                onDelta = { drags.drag(it.x, it.y) },
                onEnd = drags::finish,
                onCancel = drags::cancel,
            ),
    ) {
        ClipBody(clip, track, media, frame, widthPx)
        if (editable) ClipTrimHandles(clip, rowIndex, geometry, drags)
        ClipActionsMenu(clip, project, ts, actions, expanded = menuOpen, onDismiss = { menuOpen = false })
    }
}

@Composable
private fun BoxScope.ClipTrimHandles(
    clip: Clip,
    rowIndex: Int,
    geometry: TrackGeometry,
    drags: ClipDragController,
) {
    TrimHandle(Edge.start, clip, rowIndex, geometry, drags)
    TrimHandle(Edge.end, clip, rowIndex, geometry, drags)
}

private fun Modifier.trimTouchWidth(): Modifier = layout { measurable, constraints ->
    val shared = constraints.maxWidth / TRIM_HANDLES_PER_CLIP
    val width = shared.coerceIn(TRIM_HANDLE_WIDTH.roundToPx(), TRIM_TOUCH_WIDTH.roundToPx())
    val placeable = measurable.measure(constraints.copy(minWidth = width, maxWidth = width))
    layout(placeable.width, placeable.height) { placeable.place(0, 0) }
}

private fun Modifier.clipPlacement(ts: TimelineState, frame: ClipFrame, lift: Float, height: Dp, width: Dp): Modifier =
    offset { IntOffset(ts.usToPx(frame.startUs).roundToInt(), (lift + ROW_MARGIN.toPx()).roundToInt()) }
        .width(width)
        .height(height - ROW_MARGIN * 2)

private fun Modifier.clipBorder(selected: Boolean, colors: ColorScheme): Modifier = border(
    width = if (selected) SELECTED_BORDER else IDLE_BORDER,
    color = if (selected) colors.primary else colors.outlineVariant,
    shape = RoundedCornerShape(CLIP_CORNER),
)

@Composable
private fun clipColor(clip: Clip, track: Track, media: Media?): Color {
    val colors = MaterialTheme.colorScheme
    return when {
        media?.offline == true -> colors.errorContainer
        clip.kind == ClipKind.title -> colors.secondaryContainer
        clip.kind == ClipKind.adjustment -> colors.surfaceVariant
        clip.kind == ClipKind.generator -> colors.surfaceContainerHighest
        track.kind == TrackKind.audio -> colors.tertiaryContainer
        else -> colors.primaryContainer
    }
}

@Composable
private fun ClipBody(clip: Clip, track: Track, media: Media?, frame: ClipFrame, widthPx: Float) {
    Box(Modifier.fillMaxSize()) {
        if (media != null) ClipMediaLayer(clip, track, media, widthPx)
        ClipLabel(clip, media, frame)
    }
}

@Composable
private fun ClipLabel(clip: Clip, media: Media?, frame: ClipFrame) {
    CompositionLocalProvider(LocalContentColor provides LABEL_TEXT) {
        Row(
            modifier = Modifier
                .padding(LABEL_MARGIN)
                .clip(RoundedCornerShape(LABEL_CORNER))
                .background(LABEL_SCRIM)
                .padding(horizontal = 6.dp, vertical = 2.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (media?.offline == true) {
                Icon(
                    imageVector = Icons.Filled.CloudOff,
                    contentDescription = stringResource(R.string.timeline_clip_offline),
                    modifier = Modifier.size(14.dp),
                )
            }
            Text(
                text = stringResource(R.string.timeline_clip_label, clip.name.ifBlank { clip.text?.content.orEmpty() }, formatClock(frame.durationUs)),
                style = MaterialTheme.typography.labelSmall,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                color = LABEL_TEXT,
            )
        }
    }
}

@Composable
private fun ClipMediaLayer(clip: Clip, track: Track, media: Media, widthPx: Float) {
    if (media.offline) return
    if (track.kind == TrackKind.video && media.kind != MediaKind.audio) {
        ClipThumbnails(clip, media, widthPx, Modifier.fillMaxSize())
    } else if (media.hasAudio) {
        ClipWaveform(clip, media, Modifier.fillMaxSize())
    }
}

@Composable
private fun BoxScope.TrimHandle(
    edge: Edge,
    clip: Clip,
    rowIndex: Int,
    geometry: TrackGeometry,
    drags: ClipDragController,
) {
    val grip = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.4f)
    val alignment = if (edge == Edge.start) Alignment.CenterStart else Alignment.CenterEnd
    Box(
        modifier = Modifier
            .align(alignment)
            .fillMaxHeight()
            .trimTouchWidth()
            .trimGestures(
                onBegin = { drags.beginTrim(clip, edge, rowIndex, geometry) },
                onDelta = { dx -> drags.drag(dx, 0f) },
                onEnd = drags::finish,
                onCancel = drags::cancel,
            ),
    ) {
        Box(
            modifier = Modifier
                .align(alignment)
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
