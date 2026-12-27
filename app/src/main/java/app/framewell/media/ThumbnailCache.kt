package app.framewell.media

import app.framewell.device.BackgroundWork
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.util.LruCache
import app.framewell.model.Media
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File

class ThumbnailCache(private val context: Context) {
    suspend fun thumbnail(media: Media, timeUs: Long): Bitmap? = withContext(Dispatchers.IO) {
        require(media.id.isNotBlank()) { "Media needs a core-assigned id before it can have thumbnails" }
        val revision = media.sourceRevision ?: 0L
        val key = ThumbnailKey(media.id, revision, timeUs)
        memory.get(key) ?: loadOrExtract(media, timeUs)?.also { memory.put(key, it) }
    }

    private suspend fun loadOrExtract(media: Media, timeUs: Long): Bitmap? {
        val revision = media.sourceRevision ?: 0L
        val file = File(File(context.cacheDir, "thumbnails/${media.id}/$revision"), "$timeUs.jpg")
        BackgroundWork.checkpoint(context)
        return BitmapFactory.decodeFile(file.path) ?: extract(media, timeUs)?.also { bitmap ->
            file.writeAtomically { temp ->
                temp.outputStream().use { stream ->
                    check(bitmap.compress(Bitmap.CompressFormat.JPEG, JPEG_QUALITY, stream))
                }
            }
        }
    }

    private fun extract(media: Media, timeUs: Long): Bitmap? = try {
        MediaMetadataRetriever().use { retriever ->
            retriever.setDataSource(context, Uri.parse(media.uri))
            retriever.getScaledFrameAtTime(
                timeUs,
                MediaMetadataRetriever.OPTION_CLOSEST,
                thumbnailWidth(media),
                THUMBNAIL_HEIGHT,
                rgb565Params(),
            )
        }
    } catch (error: IllegalArgumentException) {
        null
    } catch (error: SecurityException) {
        null
    }

    private fun thumbnailWidth(media: Media): Int =
        if (media.width > 0 && media.height > 0) {
            (THUMBNAIL_HEIGHT * media.width / media.height).coerceAtLeast(1)
        } else {
            THUMBNAIL_HEIGHT
        }

    private fun rgb565Params(): MediaMetadataRetriever.BitmapParams =
        MediaMetadataRetriever.BitmapParams().apply { preferredConfig = Bitmap.Config.RGB_565 }

    internal data class ThumbnailKey(val mediaId: String, val sourceRevision: Long, val timeUs: Long)

    companion object {
        private const val THUMBNAIL_HEIGHT = 240
        private const val JPEG_QUALITY = 85
        private const val MEMORY_DIVISOR = 16L
        private const val PERCENT = 100L

        private val memory = object : LruCache<ThumbnailKey, Bitmap>((Runtime.getRuntime().maxMemory() / MEMORY_DIVISOR).toInt()) {
            override fun sizeOf(key: ThumbnailKey, value: Bitmap): Int = value.byteCount
        }

        fun trimMemory(retainedPercent: Int) {
            memory.trimToSize((memory.maxSize() * retainedPercent.toLong() / PERCENT).toInt())
        }
    }
}
