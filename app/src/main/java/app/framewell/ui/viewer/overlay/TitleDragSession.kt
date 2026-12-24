package app.framewell.ui.viewer.overlay

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import app.framewell.model.TextStyle
import app.framewell.ui.titles.textPositionRange
import app.framewell.ui.titles.textSizeRange
import kotlin.math.max

internal class TitleDragSession(
    val clipId: String,
    private val base: TextStyle,
    private val grab: TitleGrab,
    private val origin: Offset,
    private val picture: Rect,
) {
    var style by mutableStateOf(base)
        private set

    val changed: Boolean get() = style != base

    fun track(position: Offset) {
        style = if (grab == TitleGrab.Move) moved(position - origin) else resized(position)
    }

    private fun moved(delta: Offset): TextStyle = base.copy(
        x = (base.x + delta.x * 2f / picture.width).coerceIn(textPositionRange),
        y = (base.y - delta.y * 2f / picture.height).coerceIn(textPositionRange),
    )

    private fun resized(position: Offset): TextStyle {
        val center = titleCenter(base, picture)
        val reference = max((origin - center).getDistance(), MIN_REFERENCE_PX)
        val ratio = (position - center).getDistance() / reference
        return base.copy(size = (base.size * ratio).coerceIn(textSizeRange))
    }

    private companion object {
        const val MIN_REFERENCE_PX = 1f
    }
}
