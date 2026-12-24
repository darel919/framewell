package app.framewell.ui.editor

import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerId
import kotlinx.coroutines.withTimeoutOrNull

internal suspend fun AwaitPointerEventScope.awaitMenuGesture(
    menu: WorkspaceMenuState,
    geometry: StripGeometry,
    longPressMillis: Long,
): Workspace? {
    val down = awaitFirstDown(requireUnconsumed = false)
    val released = withTimeoutOrNull(longPressMillis) { awaitRelease(down.id) } != null
    if (released) {
        menu.toggleTapped()
        return null
    }
    menu.beginHold()
    followDrag(down.id, menu, geometry)
    return menu.endHold()
}

private suspend fun AwaitPointerEventScope.awaitRelease(pointerId: PointerId) {
    do {
        val change = awaitPointerEvent().changes.firstOrNull { it.id == pointerId }
    } while (change?.pressed == true)
}

private suspend fun AwaitPointerEventScope.followDrag(
    pointerId: PointerId,
    menu: WorkspaceMenuState,
    geometry: StripGeometry,
) {
    while (true) {
        val change = awaitPointerEvent().changes.firstOrNull { it.id == pointerId } ?: return
        if (!change.pressed) return
        change.consume()
        menu.highlight(geometry.workspaceAt(change.position.x))
    }
}
