package app.framewell.ui.timeline

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import app.framewell.media.ThumbnailCache
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.ui.viewer.logFailure
import app.framewell.ui.viewer.peakIndexAt
import app.framewell.ui.viewer.rememberPeaks
import app.framewell.ui.viewer.sourceTimeAt
import kotlin.math.max
import kotlin.math.roundToInt

private const val THUMBNAIL_WIDTH_PX = 160f
private const val MAX_THUMBNAILS = 12
private const val WAVEFORM_STROKE_PX = 1f

@Composable
fun ClipThumbnails(clip: Clip, media: Media, widthPx: Float, modifier: Modifier = Modifier) {
    val count = (widthPx / THUMBNAIL_WIDTH_PX).roundToInt().coerceIn(1, MAX_THUMBNAILS)
    val times = remember(clip, count) {
        List(count) { index ->
            val offset = clip.durationUs * (2 * index + 1) / (2 * count)
            clip.sourceTimeAt(clip.startUs + offset)
        }
    }
    Row(modifier) {
        for (timeUs in times) {
            ThumbnailTile(media, clip, timeUs, Modifier.weight(1f).fillMaxHeight())
        }
    }
}

@Composable
private fun ThumbnailTile(media: Media, clip: Clip, timeUs: Long, modifier: Modifier) {
    val context = LocalContext.current
    val frame by produceState<ImageBitmap?>(initialValue = null, media.id, clip, timeUs) {
        value = runCatching { ThumbnailCache(context).thumbnail(media, timeUs, clip)?.asImageBitmap() }
            .onFailure { context.logFailure("Thumbnail failed", it) }
            .getOrNull()
    }
    frame?.let { bitmap ->
        Image(bitmap = bitmap, contentDescription = null, contentScale = ContentScale.Crop, modifier = modifier)
    }
}

@Composable
fun ClipWaveform(clip: Clip, media: Media, modifier: Modifier = Modifier) {
    if (clip.reversed) return
    val peaks = rememberPeaks(media) ?: return
    val color = MaterialTheme.colorScheme.onTertiaryContainer.copy(alpha = 0.7f)
    Canvas(modifier) { drawWaveform(peaks, clip, color) }
}

private fun DrawScope.drawWaveform(peaks: FloatArray, clip: Clip, color: Color) {
    if (peaks.isEmpty()) return
    val columns = size.width.toInt().coerceAtLeast(1)
    val mid = size.height / 2f
    val span = clip.durationUs * clip.speed
    val path = Path()
    for (column in 0 until columns) {
        val fromUs = clip.sourceInUs + (span * column / columns).toLong()
        val toUs = clip.sourceInUs + (span * (column + 1) / columns).toLong()
        val first = peakIndexAt(peaks.size, fromUs)
        val last = max(first, peakIndexAt(peaks.size, toUs))
        var peak = 0f
        for (index in first..last) peak = max(peak, peaks[index])
        val reach = peak.coerceIn(0f, 1f) * mid
        path.moveTo(column + 0.5f, mid - reach)
        path.lineTo(column + 0.5f, mid + reach)
    }
    drawPath(path, color, style = Stroke(width = WAVEFORM_STROKE_PX))
}
