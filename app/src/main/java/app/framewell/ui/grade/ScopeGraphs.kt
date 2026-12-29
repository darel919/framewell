package app.framewell.ui.grade

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.render.scopes.ScopeSignal
import app.framewell.render.scopes.ScopeSampling
import app.framewell.render.scopes.Scopes
import kotlin.math.ln

private val HISTOGRAM_HEIGHT = 64.dp
private val MARKER_STROKE = 1.dp
private val TARGET_RADIUS = 5.dp
private val SCALE_LABEL_CENTER = 7.dp
private const val HISTOGRAM_ALPHA = 0.8f
private const val MARKER_ALPHA = 0.7f
private const val PARADE_ASPECT = 3f

internal enum class WaveformView { Code, Luminance }

@Composable
internal fun ScopeGraphs(scopes: Scopes, images: ScopeBitmaps, route: ScopeRoute, view: WaveformView) {
    val luminance = view == WaveformView.Luminance && scopes.signal != ScopeSignal.SDR
    Histogram(scopes.histogram)
    Text(stringResource(R.string.grade_scope_histogram, scopes.histogram.size), style = MaterialTheme.typography.bodySmall)
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        val waveform = if (luminance) images.luminance else images.waveform
        WaveformColumn(waveform, scopes.signal, route, luminance, Modifier.weight(1f))
        VectorscopeColumn(images.vectorscope, route, Modifier.weight(1f))
    }
    Image(
        bitmap = images.parade,
        contentDescription = stringResource(R.string.grade_scope_parade),
        modifier = Modifier.fillMaxWidth().aspectRatio(PARADE_ASPECT),
    )
    Excursions(scopes)
    Text(
        stringResource(R.string.grade_scope_measured, scopes.samples, scopes.samples + scopes.invalid, scopes.invalid),
        style = MaterialTheme.typography.bodySmall,
    )
    Text(
        stringResource(R.string.grade_scope_grid, scopes.width, scopes.height),
        style = MaterialTheme.typography.bodySmall,
    )
    Text(stringResource(samplingLabel(scopes.sampling)), style = MaterialTheme.typography.bodySmall)
}

private fun samplingLabel(sampling: ScopeSampling): Int = when (sampling) {
    ScopeSampling.GlesReadback -> R.string.grade_scope_sampling_gles
    ScopeSampling.CpuReplay -> R.string.grade_scope_sampling_cpu
    ScopeSampling.SourceDecode -> R.string.grade_scope_sampling_source
    ScopeSampling.SoftwareFallback -> R.string.grade_scope_sampling_fallback
    ScopeSampling.VulkanReadback -> R.string.grade_scope_sampling_vulkan
}

@Composable
private fun WaveformColumn(
    waveform: ImageBitmap,
    signal: ScopeSignal,
    route: ScopeRoute,
    luminance: Boolean,
    modifier: Modifier,
) {
    val gamut = gamutName(route.gamut)
    val markers = visibleMarkers(route.markers, luminance)
    val description = if (luminance) R.string.grade_scope_luminance else R.string.grade_scope_waveform
    Column(modifier, verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Box(Modifier.fillMaxWidth().aspectRatio(1f)) {
            Image(
                bitmap = waveform,
                contentDescription = stringResource(description),
                modifier = Modifier.fillMaxSize(),
            )
            MarkerLines(markers, luminance, Modifier.fillMaxSize())
            ScaleLabels(markers, luminance, Modifier.fillMaxSize())
        }
        Text(stringResource(waveformNoteRes(signal, luminance), gamut), style = MaterialTheme.typography.bodySmall)
        Text(markerLegend(markers), style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun VectorscopeColumn(vectorscope: ImageBitmap, route: ScopeRoute, modifier: Modifier) {
    val gamut = gamutName(route.gamut)
    Column(modifier, verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Box(Modifier.fillMaxWidth().aspectRatio(1f)) {
            Image(
                bitmap = vectorscope,
                contentDescription = stringResource(R.string.grade_scope_vectorscope),
                modifier = Modifier.fillMaxSize(),
            )
            TargetRings(route.targets, Modifier.fillMaxSize())
        }
        Text(stringResource(R.string.grade_scope_vectorscope_note, gamut), style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun Excursions(scopes: Scopes) {
    val ex = scopes.excursions
    val rgbUnder = ex[2] + ex[4] + ex[6]
    val rgbOver = ex[3] + ex[5] + ex[7]
    Text(
        stringResource(R.string.grade_scope_excursions, ex[0], ex[1], rgbUnder, rgbOver),
        style = MaterialTheme.typography.bodySmall,
    )
}

@Composable
private fun Histogram(bins: IntArray) {
    val bar = MaterialTheme.colorScheme.primary.copy(alpha = HISTOGRAM_ALPHA)
    val peak = ln(1f + (bins.maxOrNull() ?: 0))
    Canvas(Modifier.fillMaxWidth().height(HISTOGRAM_HEIGHT)) {
        val barWidth = size.width / bins.size
        bins.forEachIndexed { index, count ->
            if (count > 0) {
                drawBar(bar, index * barWidth, barWidth, size.height * (ln(1f + count) / peak))
            }
        }
    }
}

@Composable
private fun MarkerLines(markers: List<ScopeMarker>, luminance: Boolean, modifier: Modifier) {
    val line = MaterialTheme.colorScheme.onSurface.copy(alpha = MARKER_ALPHA)
    Canvas(modifier) {
        val stroke = MARKER_STROKE.toPx()
        markers.forEach { marker ->
            val y = size.height * (1f - marker.positionIn(luminance).toFloat())
            drawLine(line, start = Offset(0f, y), end = Offset(size.width, y), strokeWidth = stroke)
        }
    }
}

@Composable
private fun ScaleLabels(markers: List<ScopeMarker>, luminance: Boolean, modifier: Modifier) {
    BoxWithConstraints(modifier) {
        markers.forEach { marker ->
            Text(
                text = scaleText(marker),
                style = MaterialTheme.typography.labelSmall,
                modifier = Modifier
                    .align(Alignment.TopStart)
                    .offset(y = maxHeight * (1f - marker.positionIn(luminance).toFloat()) - SCALE_LABEL_CENTER),
            )
        }
    }
}

@Composable
private fun TargetRings(targets: List<ScopeTarget>, modifier: Modifier) {
    val ring = MaterialTheme.colorScheme.onSurface.copy(alpha = MARKER_ALPHA)
    Canvas(modifier) {
        val radius = TARGET_RADIUS.toPx()
        val stroke = MARKER_STROKE.toPx()
        targets.forEach { target ->
            val center = Offset(
                x = (target.cb.toFloat() + 0.5f) * size.width,
                y = (0.5f - target.cr.toFloat()) * size.height,
            )
            drawCircle(ring, radius = radius, center = center, style = Stroke(width = stroke))
        }
    }
}

private fun ScopeMarker.positionIn(luminance: Boolean): Double = if (luminance) nitsCode ?: code else code

private fun DrawScope.drawBar(color: Color, left: Float, width: Float, height: Float) {
    drawRect(color, topLeft = Offset(left, size.height - height), size = Size(width, height))
}
