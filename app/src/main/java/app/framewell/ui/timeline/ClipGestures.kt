package app.framewell.ui.timeline

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.heightIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerInputChange
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalViewConfiguration
import app.framewell.ui.controls.MIN_TOUCH_TARGET

private class LongPressFlag {
    var fired = false
}

@Composable
fun Modifier.clipBodyGestures(
    editable: Boolean,
    selected: Boolean,
    onTap: () -> Unit,
    onLongPress: () -> Unit,
    onBegin: () -> Unit,
    onDelta: (Offset) -> Unit,
    onEnd: () -> Unit,
    onCancel: () -> Unit,
): Modifier {
    val tap by rememberUpdatedState(onTap)
    val longPress by rememberUpdatedState(onLongPress)
    val begin by rememberUpdatedState(onBegin)
    val delta by rememberUpdatedState(onDelta)
    val end by rememberUpdatedState(onEnd)
    val cancel by rememberUpdatedState(onCancel)
    val isSelected by rememberUpdatedState(selected)
    val slop = LocalViewConfiguration.current.touchSlop
    val press = remember { LongPressFlag() }
    return this
        .pointerInput(Unit) {
            detectTapGestures(
                onTap = { tap() },
                onLongPress = {
                    press.fired = true
                    longPress()
                },
            )
        }
        .pointerInput(editable, slop) {
            awaitEachGesture {
                val down = awaitFirstDown(requireUnconsumed = false)
                press.fired = false
                clipDrag(down, slop, { clipDragMoves(editable, isSelected, press.fired) }, begin, delta, end, cancel)
            }
        }
}

private suspend fun AwaitPointerEventScope.clipDrag(
    down: PointerInputChange,
    slop: Float,
    moves: () -> Boolean,
    onBegin: () -> Unit,
    onDelta: (Offset) -> Unit,
    onEnd: () -> Unit,
    onCancel: () -> Unit,
) {
    var moving = false
    var last = down.position
    while (true) {
        val change = awaitPointerEvent().changes.firstOrNull { it.id == down.id }
        if (change == null) {
            if (moving) onCancel()
            return
        }
        if (!change.pressed) {
            if (moving) onEnd()
            return
        }
        if (!moving) {
            if (change.isConsumed || (change.position - down.position).getDistance() <= slop) continue
            if (!moves()) return
            moving = true
            onBegin()
        }
        change.consume()
        onDelta(change.position - last)
        last = change.position
    }
}

@Composable
fun Modifier.trimGestures(
    onBegin: () -> Unit,
    onDelta: (Float) -> Unit,
    onEnd: () -> Unit,
    onCancel: () -> Unit,
): Modifier = dragGestures(
    enabled = true,
    onBegin = onBegin,
    onDelta = { onDelta(it.x) },
    onEnd = onEnd,
    onCancel = onCancel,
)

@Composable
private fun Modifier.dragGestures(
    enabled: Boolean,
    onBegin: () -> Unit,
    onDelta: (Offset) -> Unit,
    onEnd: () -> Unit,
    onCancel: () -> Unit,
): Modifier {
    val begin by rememberUpdatedState(onBegin)
    val delta by rememberUpdatedState(onDelta)
    val end by rememberUpdatedState(onEnd)
    val cancel by rememberUpdatedState(onCancel)
    return this
        .heightIn(min = MIN_TOUCH_TARGET)
        .pointerInput(enabled) {
            if (enabled) {
                detectDragGestures(
                    onDragStart = { begin() },
                    onDrag = { change, amount ->
                        change.consume()
                        delta(amount)
                    },
                    onDragEnd = { end() },
                    onDragCancel = { cancel() },
                )
            }
        }
}
