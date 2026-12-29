package app.framewell.ui.viewer.overlay

import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.heightIn
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.pointerInput
import app.framewell.editor.EditorViewModel
import app.framewell.model.TextStyle
import app.framewell.ui.controls.MIN_TOUCH_TARGET
import app.framewell.ui.inspector.editClip

internal class TitleEditController(private val editor: EditorViewModel) {
    var session by mutableStateOf<TitleDragSession?>(null)
        private set
    var pending by mutableStateOf<PendingTitle?>(null)
        private set
    private var pressedAt = Offset.Zero

    fun displayed(clipId: String, committed: TextStyle): TextStyle {
        session?.takeIf { it.clipId == clipId }?.let { return it.style }
        return pending?.takeIf { it.clipId == clipId }?.style ?: committed
    }

    fun settle(clipId: String, committed: TextStyle) {
        val landed = pending?.let { it.clipId == clipId && it.style == committed } == true
        if (landed) pending = null
    }

    fun expire(edit: PendingTitle) {
        if (pending === edit) pending = null
    }

    fun press(at: Offset) {
        pressedAt = at
    }

    fun select(clipId: String) {
        editor.selectClip(clipId)
    }

    fun beginAtPress(target: TitleTarget) {
        val grab = target.grabAt(pressedAt) ?: return
        editor.selectClip(target.clipId)
        pending = null
        session = TitleDragSession(target.clipId, target.style, grab, pressedAt, target.picture)
    }

    fun track(position: Offset): Boolean {
        val active = session ?: return false
        active.track(position)
        return true
    }

    fun finish() {
        val active = session ?: return
        session = null
        if (!active.changed) return
        pending = PendingTitle(active.clipId, active.style)
        editor.editClip(active.clipId) { clip -> clip.copy(text = active.style) }
    }

    fun cancel() {
        session = null
    }
}

internal class PendingTitle(val clipId: String, val style: TextStyle)

internal fun Modifier.titleGestures(controller: TitleEditController, target: State<TitleTarget>): Modifier = this
    .heightIn(min = MIN_TOUCH_TARGET)
    .pointerInput(controller) {
        detectTapGestures(
            onPress = { at -> controller.press(at) },
            onTap = { at -> if (target.value.grabAt(at) != null) controller.select(target.value.clipId) },
        )
    }.pointerInput(controller) {
        detectDragGestures(
            onDragStart = { controller.beginAtPress(target.value) },
            onDrag = { change, _ -> if (controller.track(change.position)) change.consume() },
            onDragEnd = controller::finish,
            onDragCancel = controller::cancel,
        )
    }
