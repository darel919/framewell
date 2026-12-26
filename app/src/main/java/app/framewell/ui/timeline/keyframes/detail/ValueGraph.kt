package app.framewell.ui.timeline.keyframes.detail

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.Keyframe
import app.framewell.render.visual.Animatable
import app.framewell.render.visual.KeyframeTable
import app.framewell.ui.timeline.keyframes.GRAPH_HEIGHT
import app.framewell.ui.timeline.keyframes.GRAPH_SAMPLES
import app.framewell.ui.timeline.keyframes.KeyframeContext
import app.framewell.ui.timeline.keyframes.TimeScale
import app.framewell.ui.timeline.keyframes.labelRes
import app.framewell.ui.timeline.keyframes.lane.drawPlayhead
import app.framewell.ui.timeline.keyframes.range

private val GRAPH_KEY_RADIUS = 4.dp
private val GRAPH_CURVE_STROKE = 2.dp

@Composable
internal fun ValueGraph(
    context: KeyframeContext,
    property: Animatable,
    keys: List<Keyframe>,
    base: Float,
    selected: Set<Int>,
) {
    val durationUs = context.clip.durationUs
    val samples = remember(keys, base, durationUs) { sampleCurve(keys, base, durationUs) }
    val colors = MaterialTheme.colorScheme
    val range = property.range()
    val description = stringResource(R.string.keyframes_graph, stringResource(property.labelRes()))
    Canvas(
        Modifier
            .fillMaxWidth()
            .height(GRAPH_HEIGHT)
            .semantics { contentDescription = description },
    ) {
        val scale = TimeScale(size.width, durationUs)
        drawCurve(samples, range, colors.primary)
        drawGraphKeys(keys, selected, range, scale, colors)
        if (context.playheadVisible) {
            drawPlayhead(scale.xOf(context.clipTimeUs), colors.tertiary)
        }
    }
}

private fun sampleCurve(keys: List<Keyframe>, base: Float, durationUs: Long): FloatArray {
    if (keys.isEmpty()) return FloatArray(0)
    val table = KeyframeTable(keys, base)
    return FloatArray(GRAPH_SAMPLES) { index -> table.valueAt(durationUs * index / (GRAPH_SAMPLES - 1)) }
}

private fun valueY(value: Float, range: ClosedFloatingPointRange<Float>, height: Float): Float =
    ((range.endInclusive - value) / (range.endInclusive - range.start) * height).coerceIn(0f, height)

private fun DrawScope.drawCurve(samples: FloatArray, range: ClosedFloatingPointRange<Float>, color: Color) {
    if (samples.isEmpty()) return
    val path = Path()
    samples.forEachIndexed { index, value ->
        val x = size.width * index / (samples.size - 1)
        val y = valueY(value, range, size.height)
        if (index == 0) path.moveTo(x, y) else path.lineTo(x, y)
    }
    drawPath(path, color, style = Stroke(width = GRAPH_CURVE_STROKE.toPx()))
}

private fun DrawScope.drawGraphKeys(
    keys: List<Keyframe>,
    selected: Set<Int>,
    range: ClosedFloatingPointRange<Float>,
    scale: TimeScale,
    colors: ColorScheme,
) {
    val radius = GRAPH_KEY_RADIUS.toPx()
    keys.forEachIndexed { index, key ->
        val center = Offset(scale.xOf(key.timeUs), valueY(key.value, range, size.height))
        val tint = if (index in selected) colors.onSurface else colors.primary
        drawCircle(tint, radius, center)
    }
}
