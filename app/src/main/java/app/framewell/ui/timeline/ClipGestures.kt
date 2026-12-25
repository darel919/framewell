package app.framewell.ui.timeline

import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.pointerInput

@Composable
fun Modifier.clipBodyGestures(
    enabled: Boolean,
    onTap: () -> Unit,
    onLongPress: () -> Unit,
    onBegin: () -> Unit,
    onDelta: (Offset) -> Unit,
    onEnd: () -> Unit,
    onCancel: () -> Unit,
): Modifier {
    val tap by rememberUpdatedState(onTap)
    val longPress by rememberUpdatedState(onLongPress)
    return this
        .pointerInput(Unit) { detectTapGestures(onTap = { tap() }, onLongPress = { longPress() }) }
        .dragGestures(enabled, onBegin, onDelta, onEnd, onCancel)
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
    return pointerInput(enabled) {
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
