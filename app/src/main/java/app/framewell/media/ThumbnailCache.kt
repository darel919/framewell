package app.framewell.media

import app.framewell.device.BackgroundWork
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import android.util.LruCache
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.MediaKind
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
        extract(media, timeUs)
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
    ): Bitmap? = try {
        if (media.kind == MediaKind.image) {
            context.contentResolver.openInputStream(Uri.parse(media.uri))?.use { BitmapFactory.decodeStream(it) }
        } else {
            val track = media.selectedVideoTrackIndex ?: return null
            MediaFile.open(context, Uri.parse(media.uri)).use { file ->
                val width = thumbnailWidth(media)
                val pixels = NativeMedia.frame(
                    file.fd,
                    file.offset,
                    file.length,
                    track,
                    timeUs,
                    width,
                    THUMBNAIL_HEIGHT,
                )
                Bitmap.createBitmap(pixels, width, THUMBNAIL_HEIGHT, Bitmap.Config.ARGB_8888)
            }
        }
    } catch (error: Exception) {
        null
    }

    private fun thumbnailWidth(media: Media): Int =
        if (media.width > 0 && media.height > 0) {
            (THUMBNAIL_HEIGHT * media.width / media.height).coerceAtLeast(1)
        } else {
            THUMBNAIL_HEIGHT
        }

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
