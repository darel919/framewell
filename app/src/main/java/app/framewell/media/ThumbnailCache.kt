package app.framewell.media

import app.framewell.device.BackgroundWork
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.util.LruCache
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.render.timeline.modelJson
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import java.io.File

internal fun decodedSourceKey(stage: String, media: Media, clip: Clip?, timeUs: Long): String =
    askCore("render", "decodedSourceKey") {
        put("stage", stage)
        put("media", modelJson(Media.serializer(), media))
        put("clip", clip?.let { modelJson(Clip.serializer(), it) } ?: JsonNull)
        put("timeUs", timeUs)
    }.jsonPrimitive.content

class ThumbnailCache(private val context: Context) {
    suspend fun thumbnail(media: Media, timeUs: Long, clip: Clip? = null): Bitmap? = withContext(Dispatchers.IO) {
        require(media.id.isNotBlank()) { "Media needs a core-assigned id before it can have thumbnails" }
        val key = decodedSourceKey(THUMBNAIL_STAGE, media, clip, timeUs)
        memory.get(key) ?: loadOrExtract(media, key, timeUs)?.also { memory.put(key, it) }
    }

    suspend fun analysisFrame(media: Media, timeUs: Long): Bitmap? = withContext(Dispatchers.IO) {
        extract(media, timeUs, argb8888Params())
    }

    private suspend fun loadOrExtract(media: Media, key: String, timeUs: Long): Bitmap? {
        val file = File(File(context.cacheDir, "thumbnails"), "$key.jpg")
        BackgroundWork.checkpoint(context)
        return BitmapFactory.decodeFile(file.path) ?: extract(media, timeUs)?.also { bitmap ->
            file.writeAtomically { temp ->
                temp.outputStream().use { stream ->
                    check(bitmap.compress(Bitmap.CompressFormat.JPEG, JPEG_QUALITY, stream))
                }
            }
        }
    }

    private fun extract(
        media: Media,
        timeUs: Long,
        params: MediaMetadataRetriever.BitmapParams = rgb565Params(),
    ): Bitmap? = try {
        MediaMetadataRetriever().use { retriever ->
            retriever.setDataSource(context, Uri.parse(media.uri))
            retriever.getScaledFrameAtTime(
                timeUs,
                MediaMetadataRetriever.OPTION_CLOSEST,
                thumbnailWidth(media),
                THUMBNAIL_HEIGHT,
                params,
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

    private fun argb8888Params(): MediaMetadataRetriever.BitmapParams =
        MediaMetadataRetriever.BitmapParams().apply { preferredConfig = Bitmap.Config.ARGB_8888 }

    companion object {
        private const val THUMBNAIL_STAGE = "thumbnail"
        private const val THUMBNAIL_HEIGHT = 240
        private const val JPEG_QUALITY = 85
        private const val MEMORY_DIVISOR = 16L
        private const val PERCENT = 100L

        private val memory = object : LruCache<String, Bitmap>((Runtime.getRuntime().maxMemory() / MEMORY_DIVISOR).toInt()) {
            override fun sizeOf(key: String, value: Bitmap): Int = value.byteCount
        }

        fun trimMemory(retainedPercent: Int) {
            memory.trimToSize((memory.maxSize() * retainedPercent.toLong() / PERCENT).toInt())
        }
    }
}
