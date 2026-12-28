package app.framewell.playback

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.ColorSpace
import android.net.Uri
import android.util.Log
import androidx.annotation.Keep
import app.framewell.media.MediaFile
import java.io.Closeable
import java.io.File
import java.io.IOException

internal fun locationUri(location: String): Uri =
    if (location.contains("://")) Uri.parse(location) else Uri.fromFile(File(location))

@Keep
class PreviewFiles(private val context: Context) : Closeable {
    private var source: MediaFile? = null

    @Synchronized
    fun open(location: String): LongArray = runCatching {
        source?.close()
        val file = MediaFile.open(context, locationUri(location)).also { source = it }
        longArrayOf(file.fd.toLong(), file.offset, file.length)
    }.getOrElse { failure ->
        Log.w(TAG, "Cannot open a preview source", failure)
        longArrayOf(-1L, 0L, 0L)
    }

    @Synchronized
    fun still(location: String, width: Int, height: Int): IntArray = runCatching {
        decodeStill(locationUri(location), width, height)
    }.getOrElse { failure ->
        Log.w(TAG, "Cannot decode a preview still", failure)
        IntArray(0)
    }

    @Synchronized
    fun stillHead(location: String): ByteArray = runCatching {
        readHead(locationUri(location))
    }.getOrElse { failure ->
        Log.w(TAG, "Cannot read a still header", failure)
        ByteArray(0)
    }

    @Synchronized
    override fun close() {
        source?.close()
        source = null
    }

    private fun decodeStill(uri: Uri, width: Int, height: Int): IntArray {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        context.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, bounds) }
        val options = BitmapFactory.Options().apply {
            inSampleSize = sampleSize(bounds, width, height)
            inPreferredColorSpace = ColorSpace.get(ColorSpace.Named.SRGB)
        }
        val decoded = context.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, options) }
            ?: throw IOException("The still has no picture")
        val sized = if (decoded.width == width && decoded.height == height) {
            decoded
        } else {
            Bitmap.createScaledBitmap(decoded, width, height, true).also { decoded.recycle() }
        }
        val pixels = IntArray(width * height)
        sized.getPixels(pixels, 0, width, 0, 0, width, height)
        sized.recycle()
        return pixels
    }

    private fun readHead(uri: Uri): ByteArray {
        val buffer = ByteArray(STILL_HEAD_BYTES)
        val count = context.contentResolver.openInputStream(uri)?.use { input ->
            var filled = 0
            while (filled < buffer.size) {
                val read = input.read(buffer, filled, buffer.size - filled)
                if (read < 0) break
                filled += read
            }
            filled
        } ?: 0
        return buffer.copyOf(count)
    }

    private fun sampleSize(bounds: BitmapFactory.Options, width: Int, height: Int): Int {
        var sample = 1
        while (bounds.outWidth / (sample * 2) >= width && bounds.outHeight / (sample * 2) >= height) sample *= 2
        return sample
    }

    private companion object {
        const val TAG = "PreviewFiles"
        const val STILL_HEAD_BYTES = 256 * 1024
    }
}
