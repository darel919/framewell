package app.framewell.ui.grade

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.media.ThumbnailCache
import app.framewell.model.Media
import app.framewell.render.scopes.ScopeAnalyzer
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlin.math.ln

private val HISTOGRAM_HEIGHT = 64.dp
private const val HISTOGRAM_ALPHA = 0.8f

@Composable
fun ScopesSection(media: Media?, sourceUs: Long, playing: Boolean) {
    val context = LocalContext.current
    val thumbnails = remember(context) { ThumbnailCache(context.applicationContext) }
    val frame by produceState<ScopeFrame?>(initialValue = null, media, sourceUs, playing) {
        if (media == null) {
            value = null
            return@produceState
        }
        if (playing) return@produceState
        value = thumbnails.thumbnail(media, sourceUs)?.let { source ->
            withContext(Dispatchers.Default) { ScopeAnalyzer.analyze(source).toFrame() }
        }
    }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        val current = frame
        when {
            playing -> Text(stringResource(R.string.grade_scopes_paused), style = MaterialTheme.typography.bodySmall)
            current == null -> Text(stringResource(R.string.grade_scopes_unavailable), style = MaterialTheme.typography.bodySmall)
            else -> ScopeGraphs(current)
        }
    }
}

@Composable
private fun ScopeGraphs(frame: ScopeFrame) {
    Histogram(frame.histogram)
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Image(
            bitmap = frame.waveform,
            contentDescription = stringResource(R.string.grade_scope_waveform),
            modifier = Modifier.weight(1f).aspectRatio(1f),
        )
        Image(
            bitmap = frame.vectorscope,
            contentDescription = stringResource(R.string.grade_scope_vectorscope),
            modifier = Modifier.weight(1f).aspectRatio(1f),
        )
    }
}

@Composable
private fun Histogram(bins: IntArray) {
    val bar = MaterialTheme.colorScheme.primary.copy(alpha = HISTOGRAM_ALPHA)
    val peak = ln(1f + (bins.maxOrNull() ?: 0).coerceAtLeast(1))
    Canvas(Modifier.fillMaxWidth().height(HISTOGRAM_HEIGHT)) {
        val barWidth = size.width / bins.size
        bins.forEachIndexed { index, count ->
            val barHeight = size.height * (ln(1f + count) / peak)
            drawBar(bar, index * barWidth, barWidth, barHeight)
        }
    }
}

private fun DrawScope.drawBar(color: Color, left: Float, width: Float, height: Float) {
    drawRect(color, topLeft = Offset(left, size.height - height), size = Size(width, height))
}
