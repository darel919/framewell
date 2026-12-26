package app.framewell.ui.timeline.keyframes.lane

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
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
import app.framewell.model.Keyframe
import app.framewell.render.visual.Animatable
import app.framewell.ui.controls.MIN_TOUCH_TARGET
import app.framewell.ui.timeline.keyframes.KEY_HIT_SLOP
import app.framewell.ui.timeline.keyframes.KEY_RADIUS
import app.framewell.ui.timeline.keyframes.KeyframeContext
import app.framewell.ui.timeline.keyframes.LANE_HEIGHT
import app.framewell.ui.timeline.keyframes.TimeScale
import app.framewell.ui.timeline.keyframes.diamondPath
import app.framewell.ui.timeline.keyframes.draggedTime
import app.framewell.ui.timeline.keyframes.labelRes
import app.framewell.ui.timeline.keyframes.moveKey
import app.framewell.ui.timeline.keyframes.nearestIndex

internal data class LaneDrag(val index: Int, val timeUs: Long)

@Composable
internal fun KeyframeLane(
    context: KeyframeContext,
    property: Animatable,
    keys: List<Keyframe>,
    modifier: Modifier = Modifier,
) {
    var widthPx by remember { mutableFloatStateOf(0f) }
    val draft = remember(keys) { mutableStateOf<LaneDrag?>(null) }
    val current by rememberUpdatedState(context)
    val slopPx = with(LocalDensity.current) { KEY_HIT_SLOP.toPx() }
    val selected = context.ui.selection?.takeIf { it.property == property }?.indices.orEmpty()
    val colors = MaterialTheme.colorScheme
    val description = stringResource(R.string.keyframes_lane, stringResource(property.labelRes()))
    Canvas(
        modifier
            .height(LANE_HEIGHT)
            .onSizeChanged { widthPx = it.width.toFloat() }
            .semantics { contentDescription = description }
            .keyTap(keys, widthPx, slopPx, { current }, property)
            .keyDrag(keys, widthPx, slopPx, { current }, property, draft),
    ) {
        val scale = TimeScale(size.width, context.clip.durationUs)
        drawTrack(colors.outlineVariant)
        drawKeys(keys, draft.value, selected, scale, colors)
        if (context.playheadVisible) {
            drawPlayhead(scale.xOf(context.clipTimeUs), colors.tertiary)
        }
    }
}

private fun Modifier.keyTap(
    keys: List<Keyframe>,
    widthPx: Float,
    slopPx: Float,
    context: () -> KeyframeContext,
    property: Animatable,
): Modifier = heightIn(min = MIN_TOUCH_TARGET).pointerInput(keys, widthPx) {
    detectTapGestures(
        onTap = { at ->
            val ctx = context()
            val scale = TimeScale(widthPx, ctx.clip.durationUs)
            val hit = keys.nearestIndex(scale, at.x, slopPx)
            if (hit != null) ctx.ui.select(property, hit) else ctx.seek(scale.timeOf(at.x))
        },
        onLongPress = { at ->
            val ctx = context()
            val hit = keys.nearestIndex(TimeScale(widthPx, ctx.clip.durationUs), at.x, slopPx)
            if (hit != null) ctx.ui.toggle(property, hit)
        },
    )
}

private fun Modifier.keyDrag(
    keys: List<Keyframe>,
    widthPx: Float,
    slopPx: Float,
    context: () -> KeyframeContext,
    property: Animatable,
    draft: MutableState<LaneDrag?>,
): Modifier = heightIn(min = MIN_TOUCH_TARGET).pointerInput(keys, widthPx) {
    detectHorizontalDragGestures(
        onDragStart = { at ->
            val ctx = context()
            val hit = keys.nearestIndex(TimeScale(widthPx, ctx.clip.durationUs), at.x, slopPx)
            if (hit != null) {
                draft.value = LaneDrag(hit, keys[hit].timeUs)
                ctx.ui.select(property, hit)
            }
        },
        onHorizontalDrag = { change, _ ->
            change.consume()
            val active = draft.value ?: return@detectHorizontalDragGestures
            val ctx = context()
            val scale = TimeScale(widthPx, ctx.clip.durationUs)
            val timeUs = keys.draggedTime(active.index, scale.timeOf(change.position.x), ctx.clip.durationUs, ctx.frameUs)
            draft.value = active.copy(timeUs = timeUs)
        },
        onDragEnd = {
            val active = draft.value
            val ctx = context()
            if (active == null || keys.getOrNull(active.index)?.timeUs == active.timeUs) {
                draft.value = null
            } else {
                ctx.editor.moveKey(ctx.clip.id, property, active.index, active.timeUs)
            }
        },
        onDragCancel = { draft.value = null },
    )
}

private fun DrawScope.drawTrack(color: Color) {
    val centerY = size.height / 2f
    drawLine(color = color, start = Offset(0f, centerY), end = Offset(size.width, centerY), strokeWidth = 1.dp.toPx())
}

private fun DrawScope.drawKeys(
    keys: List<Keyframe>,
    draft: LaneDrag?,
    selected: Set<Int>,
    scale: TimeScale,
    colors: ColorScheme,
) {
    val centerY = size.height / 2f
    val radius = KEY_RADIUS.toPx()
    keys.forEachIndexed { index, key ->
        val timeUs = draft?.takeIf { it.index == index }?.timeUs ?: key.timeUs
        val path = diamondPath(Offset(scale.xOf(timeUs), centerY), radius)
        drawPath(path, colors.primary)
        if (index in selected) {
            drawPath(path, colors.onSurface, style = Stroke(width = 2.dp.toPx()))
        }
    }
}
