package app.framewell.ui.viewer.overlay

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.unit.IntSize
import app.framewell.model.TextStyle
import kotlin.math.max
import kotlin.math.min

internal enum class TitleGrab { Move, TopLeft, TopRight, BottomLeft, BottomRight }

internal data class TitleTarget(
    val clipId: String,
    val style: TextStyle,
    val box: Rect,
    val picture: Rect,
    val touchPx: Float,
) {
    fun grabAt(point: Offset): TitleGrab? = cornerAt(point) ?: TitleGrab.Move.takeIf { bodyArea().contains(point) }

    private fun cornerAt(point: Offset): TitleGrab? {
        val corners = listOf(
            TitleGrab.TopLeft to box.topLeft,
            TitleGrab.TopRight to box.topRight,
            TitleGrab.BottomLeft to box.bottomLeft,
            TitleGrab.BottomRight to box.bottomRight,
        )
        return corners.firstOrNull { (_, corner) -> touchAround(corner).contains(point) }?.first
    }

    private fun touchAround(center: Offset): Rect =
        Rect(center - Offset(touchPx / 2f, touchPx / 2f), Size(touchPx, touchPx))

    private fun bodyArea(): Rect {
        val size = Size(max(box.width, touchPx), max(box.height, touchPx))
        return Rect(box.center - Offset(size.width / 2f, size.height / 2f), size)
    }
}

internal fun pictureRect(viewport: IntSize, projectWidth: Int, projectHeight: Int): Rect {
    val aspect = projectWidth.coerceAtLeast(1).toFloat() / projectHeight.coerceAtLeast(1)
    val width = min(viewport.width.toFloat(), viewport.height * aspect)
    val height = width / aspect
    val left = (viewport.width - width) / 2f
    val top = (viewport.height - height) / 2f
    return Rect(left, top, left + width, top + height)
}

internal fun titleCenter(style: TextStyle, picture: Rect): Offset = Offset(
    x = picture.left + (style.x + 1f) / 2f * picture.width,
    y = picture.top + (1f - style.y) / 2f * picture.height,
)

internal fun titleBox(style: TextStyle, picture: Rect, text: Size): Rect =
    Rect(titleCenter(style, picture) - Offset(text.width / 2f, text.height / 2f), text)
