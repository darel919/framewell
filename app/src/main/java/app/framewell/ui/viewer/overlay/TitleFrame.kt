package app.framewell.ui.viewer.overlay

import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.dp

private val FRAME_STROKE = 2.dp
private val HANDLE_RADIUS = 6.dp

internal fun DrawScope.drawTitleFrame(box: Rect, color: Color) {
    drawRect(color = color, topLeft = box.topLeft, size = box.size, style = Stroke(width = FRAME_STROKE.toPx()))
    val radius = HANDLE_RADIUS.toPx()
    listOf(box.topLeft, box.topRight, box.bottomLeft, box.bottomRight).forEach { corner ->
        drawCircle(color = color, radius = radius, center = corner)
    }
}
