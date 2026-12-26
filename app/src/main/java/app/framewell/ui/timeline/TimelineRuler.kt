package app.framewell.ui.timeline

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.ui.controls.MIN_TOUCH_TARGET
import app.framewell.ui.viewer.formatClock
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import kotlin.math.max

internal val RULER_HEIGHT: Dp = 48.dp
private val MIN_TICK_SPACING: Dp = 72.dp
private const val LABEL_INSET_PX = 4f
private const val TICK_MARGIN_PX = 60f
private const val TICK_HEIGHT_FRACTION = 0.6f
private const val MICROS_PER_SECOND = 1_000_000f
private val TICK_STEPS_US = longArrayOf(
    100_000L, 250_000L, 500_000L,
    1_000_000L, 2_000_000L, 5_000_000L, 10_000_000L, 15_000_000L, 30_000_000L,
    60_000_000L, 120_000_000L, 300_000_000L, 600_000_000L, 1_800_000_000L, 3_600_000_000L,
)

internal fun tickStepUs(pxPerSecond: Float, minSpacingPx: Float): Long =
    TICK_STEPS_US.firstOrNull { (it / MICROS_PER_SECOND) * pxPerSecond >= minSpacingPx } ?: TICK_STEPS_US.last()

@Composable
fun TimelineRuler(ts: TimelineState, actions: TimelineActions, width: Dp) {
    val density = LocalDensity.current
    val measurer = rememberTextMeasurer()
    val labelStyle = MaterialTheme.typography.labelSmall
    val labelColor = MaterialTheme.colorScheme.onSurfaceVariant
    val tickColor = MaterialTheme.colorScheme.outline
    val minSpacingPx = with(density) { MIN_TICK_SPACING.toPx() }
    val label = stringResource(R.string.a11y_timeline_ruler)
    val scope = rememberCoroutineScope()
    Canvas(
        Modifier
            .width(width)
            .height(RULER_HEIGHT)
            .semantics { contentDescription = label }
            .seekGestures(ts, actions, scope),
    ) {
        val step = tickStepUs(ts.pxPerSecond, minSpacingPx)
        val end = ts.visibleEndPx() + TICK_MARGIN_PX
        var tick = max(0L, ts.pxToUs(ts.visibleStartPx() - TICK_MARGIN_PX) / step * step)
        while (ts.usToPx(tick) <= end) {
            val x = ts.usToPx(tick)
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
                style = labelStyle.copy(color = labelColor),
                softWrap = false,
            )
            tick += step
        }
    }
}

private fun Modifier.seekGestures(ts: TimelineState, actions: TimelineActions, scope: CoroutineScope): Modifier = this
    .heightIn(min = MIN_TOUCH_TARGET)
    .pointerInput(ts) {
        detectTapGestures(onTap = { actions.seek(ts.pxToUs(it.x)) })
    }
    .pointerInput(ts) {
        detectDragGestures(
            onDrag = { change, drag ->
                change.consume()
                scope.launch { ts.scroll.scrollBy(-drag.x) }
            },
        )
    }
