package app.framewell.ui.timeline

import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.type

enum class TimelineAction { PlayPause, Split, Delete, RippleDelete, Undo, Redo, TrimStart, TrimEnd, AddMarker, MatchFrame }

fun KeyEvent.toTimelineAction(): TimelineAction? {
    if (type != KeyEventType.KeyDown) return null
    return when {
        key == Key.Spacebar -> TimelineAction.PlayPause
        key == Key.S && !isCtrlPressed -> TimelineAction.Split
        key == Key.Delete || key == Key.Backspace -> if (isShiftPressed) TimelineAction.RippleDelete else TimelineAction.Delete
        key == Key.Z && isCtrlPressed && isShiftPressed -> TimelineAction.Redo
        key == Key.Z && isCtrlPressed -> TimelineAction.Undo
        key == Key.Y && isCtrlPressed -> TimelineAction.Redo
        key == Key.I -> TimelineAction.TrimStart
        key == Key.O -> TimelineAction.TrimEnd
        key == Key.M -> TimelineAction.AddMarker
        key == Key.F -> TimelineAction.MatchFrame
        else -> null
    }
}
