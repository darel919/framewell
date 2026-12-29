package app.framewell.ui.timeline

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.unit.dp

private const val BAND_ALPHA = 0.16f
private const val EDGE_WIDTH_PX = 2f
private val FLAG_WIDTH = 8.dp

@Composable
internal fun RangeOverlay(ts: TimelineState) {
    val marks = ts.rangeMarks
    val color = MaterialTheme.colorScheme.tertiary
    Canvas(Modifier.fillMaxSize()) {
        val scrollPx = ts.scroll.value.toFloat()
        val inX = marks.inUs?.let { ts.usToPx(it) - scrollPx }
        val outX = marks.outUs?.let { ts.usToPx(it) - scrollPx }
        if (inX != null && outX != null && outX > inX) {
            drawRect(color, Offset(inX, 0f), Size(outX - inX, size.height), alpha = BAND_ALPHA)
        }
        inX?.let { drawEdge(it, color, flagLeftOf = false) }
        outX?.let { drawEdge(it, color, flagLeftOf = true) }
    }
}

private fun DrawScope.drawEdge(x: Float, color: Color, flagLeftOf: Boolean) {
    drawLine(color, Offset(x, 0f), Offset(x, size.height), strokeWidth = EDGE_WIDTH_PX)
    val flagWidth = FLAG_WIDTH.toPx()
    val flagLeft = if (flagLeftOf) x - flagWidth else x
    drawRect(color, Offset(flagLeft, 0f), Size(flagWidth, RULER_HEIGHT.toPx()))
}
