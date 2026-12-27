package app.framewell.ui.inspector

import app.framewell.device.BackgroundWork
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import app.framewell.media.ThumbnailCache
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.MediaKind
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

internal class SampledFrames(val pixels: List<IntArray>, val requested: Int)

internal class AutoColorFrames(private val context: Context) {
    private val thumbnails = ThumbnailCache(context)

    suspend fun sample(clip: Clip, media: Media): SampledFrames =
        if (media.kind == MediaKind.image) sampleImage(media) else sampleVideo(clip, media)

    private suspend fun sampleImage(media: Media): SampledFrames {
        BackgroundWork.checkpoint(context)
        val bitmap = withContext(Dispatchers.IO) { decodeImage(media) }
        val pixels = bitmap?.let { withContext(Dispatchers.Default) { pixelsOf(it) } }
        return SampledFrames(pixels = listOfNotNull(pixels), requested = 1)
    }

    private suspend fun sampleVideo(clip: Clip, media: Media): SampledFrames {
        val times = sampleTimesUs(clip)
        val pixels = times.mapNotNull { timeUs ->
            BackgroundWork.checkpoint(context)
            thumbnails.thumbnail(media, timeUs, clip)?.let { bitmap ->
                withContext(Dispatchers.Default) { pixelsOf(bitmap) }
            }
        }
        return SampledFrames(pixels = pixels, requested = times.size)
    }

    private fun decodeImage(media: Media): Bitmap? {
        val uri = Uri.parse(media.uri)
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        context.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, bounds) }
        if (bounds.outHeight <= 0) return null
        val options = BitmapFactory.Options().apply { inSampleSize = sampleSizeFor(bounds.outHeight) }
        return context.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, options) }
    }

    private fun sampleSizeFor(height: Int): Int =
        Integer.highestOneBit((height / ANALYSIS_HEIGHT).coerceAtLeast(1))

    private fun sampleTimesUs(clip: Clip): List<Long> {
        val span = (clip.durationUs * clip.speed).toLong()
        return List(SAMPLE_COUNT) { index ->
            clip.sourceInUs + span * (2 * index + 1) / (2 * SAMPLE_COUNT)
        }.distinct()
    }

    private fun pixelsOf(bitmap: Bitmap): IntArray {
        val pixels = IntArray(bitmap.width * bitmap.height)
        bitmap.getPixels(pixels, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height)
        return pixels
    }

    private companion object {
        const val SAMPLE_COUNT = 5
        const val ANALYSIS_HEIGHT = 240
    }
}
