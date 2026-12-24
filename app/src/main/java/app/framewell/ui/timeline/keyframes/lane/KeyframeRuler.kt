package app.framewell.ui.timeline.keyframes.lane

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp
import app.framewell.ui.timeline.RULER_HEIGHT
import app.framewell.ui.timeline.keyframes.KeyframeContext
import app.framewell.ui.timeline.keyframes.TICK_MIN_SPACING
import app.framewell.ui.timeline.keyframes.TimeScale
import app.framewell.ui.timeline.tickStepUs
import app.framewell.ui.viewer.formatClock

private const val TICK_HEIGHT_FRACTION = 0.6f
private const val LABEL_INSET_PX = 4f

@Composable
internal fun KeyframeRuler(context: KeyframeContext, modifier: Modifier = Modifier) {
    var widthPx by remember { mutableFloatStateOf(0f) }
    val current by rememberUpdatedState(context)
    val measurer = rememberTextMeasurer()
    val colors = MaterialTheme.colorScheme
    val labelStyle = MaterialTheme.typography.labelSmall.copy(color = colors.onSurfaceVariant)
    val minSpacingPx = with(LocalDensity.current) { TICK_MIN_SPACING.toPx() }
    val durationUs = context.clip.durationUs
    Canvas(
        modifier
            .height(RULER_HEIGHT)
            .onSizeChanged { widthPx = it.width.toFloat() }
            .pointerInput(durationUs, widthPx) {
                detectTapGestures(onTap = { current.seek(TimeScale(widthPx, durationUs).timeOf(it.x)) })
            }
            .pointerInput(durationUs, widthPx) {
                detectHorizontalDragGestures(
                    onDragStart = { current.seek(TimeScale(widthPx, durationUs).timeOf(it.x)) },
                    onHorizontalDrag = { change, _ ->
                        change.consume()
                        current.seek(TimeScale(widthPx, durationUs).timeOf(change.position.x))
                    },
                )
            },
    ) {
        val scale = TimeScale(size.width, durationUs)
        drawTicks(scale, tickStepUs(scale.pxPerSecond, minSpacingPx), durationUs, measurer, labelStyle, colors.outline)
        if (context.playheadVisible) {
            drawPlayhead(scale.xOf(context.clipTimeUs), colors.tertiary)
        }
    }
}

private fun DrawScope.drawTicks(
    scale: TimeScale,
    step: Long,
    durationUs: Long,
    measurer: TextMeasurer,
    style: TextStyle,
    tickColor: Color,
) {
    var tick = 0L
    while (tick <= durationUs) {
        val x = scale.xOf(tick)
        drawLine(
            color = tickColor,
            start = Offset(x, size.height * TICK_HEIGHT_FRACTION),
            end = Offset(x, size.height),
            strokeWidth = 1f,
        )
        drawText(
            textMeasurer = measurer,
            text = formatClock(tick),
            topLeft = Offset(x + LABEL_INSET_PX, LABEL_INSET_PX),
            style = style,
            softWrap = false,
        )
        tick += step
    }
}

internal fun DrawScope.drawPlayhead(x: Float, color: Color) {
    drawLine(color = color, start = Offset(x, 0f), end = Offset(x, size.height), strokeWidth = 2.dp.toPx())
}
