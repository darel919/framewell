package app.framewell.playback

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.ColorSpace
import android.graphics.Paint
import android.net.Uri
import android.os.Build
import android.util.Log
import androidx.annotation.Keep
import app.framewell.media.MediaFile
import java.io.Closeable
import java.io.File
import java.io.IOException
import java.nio.ShortBuffer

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
    fun still(
        location: String,
        width: Int,
        height: Int,
        displayP3: Boolean,
        baseLayer: Boolean,
    ): ShortArray = runCatching {
        decodeStill(locationUri(location), width, height, displayP3, baseLayer)
    }.getOrElse { failure ->
        Log.w(TAG, "Cannot decode a preview still", failure)
        ShortArray(0)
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

    private fun decodeStill(
        uri: Uri,
        width: Int,
        height: Int,
        displayP3: Boolean,
        baseLayer: Boolean,
    ): ShortArray {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        context.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, bounds) }
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0 || width <= 0 || height <= 0) {
            throw IOException("The still has invalid dimensions")
        }
        val targetSpace = ColorSpace.get(
            if (displayP3) ColorSpace.Named.DISPLAY_P3 else ColorSpace.Named.SRGB,
        )
        val options = BitmapFactory.Options().apply {
            inSampleSize = sampleSize(bounds, width, height)
            inPreferredConfig = Bitmap.Config.RGBA_F16
            inPreferredColorSpace = targetSpace
            inDither = false
        }
        val decoded = context.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, options) }
            ?: throw IOException("The still has no picture")
        if (decoded.config != Bitmap.Config.RGBA_F16) {
            decoded.recycle()
            throw IOException("The still decoder did not preserve RGBA_F16 pixels")
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            val hasGainmap = decoded.hasGainmap()
            if (hasGainmap && !baseLayer) {
                decoded.recycle()
                throw IOException("The still decoder found unreported HDR gain-map data")
            }
            if (hasGainmap) decoded.setGainmap(null)
        }
        val converted = convertToTarget(decoded, targetSpace, displayP3)
        val sized = try {
            if (converted.width == width && converted.height == height) converted
            else Bitmap.createScaledBitmap(converted, width, height, true)
        } catch (failure: Throwable) {
            converted.recycle()
            throw failure
        }
        if (sized !== converted) converted.recycle()
        return copyRgbaF16(sized, width, height)
    }

    private fun convertToTarget(
        decoded: Bitmap,
        targetSpace: ColorSpace,
        displayP3: Boolean,
    ): Bitmap {
        val sourceSpace = decoded.colorSpace ?: run {
            decoded.recycle()
            throw IOException("The still decoder did not report a color space")
        }
        if (displayP3 && !sourceSpace.isWideGamut) {
            decoded.recycle()
            throw IOException("The still decoder did not preserve the Display P3 gamut")
        }
        if (sourceSpace == targetSpace) return decoded
        val converted = Bitmap.createBitmap(
            decoded.width,
            decoded.height,
            Bitmap.Config.RGBA_F16,
            decoded.hasAlpha(),
            targetSpace,
        )
        try {
            Canvas(converted).drawBitmap(decoded, 0f, 0f, Paint())
        } catch (failure: Throwable) {
            converted.recycle()
            decoded.recycle()
            throw failure
        }
        decoded.recycle()
        return converted
    }

    private fun copyRgbaF16(bitmap: Bitmap, width: Int, height: Int): ShortArray {
        try {
            if (bitmap.config != Bitmap.Config.RGBA_F16 || bitmap.rowBytes % 2 != 0) {
                throw IOException("The still decoder returned an unsupported pixel layout")
            }
            val rowShorts = bitmap.rowBytes / 2
            val rowPixels = Math.multiplyExact(width, 4)
            if (rowShorts < rowPixels) throw IOException("The still decoder returned a short pixel row")
            val count = Math.multiplyExact(Math.multiplyExact(width, height), 4)
            val raw = ShortArray(Math.multiplyExact(rowShorts, height))
            bitmap.copyPixelsToBuffer(ShortBuffer.wrap(raw))
            if (rowShorts == rowPixels) return raw
            val pixels = ShortArray(count)
            for (row in 0 until height) {
                System.arraycopy(raw, row * rowShorts, pixels, row * rowPixels, rowPixels)
            }
            return pixels
        } finally {
            bitmap.recycle()
        }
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
        while (
            sample <= Int.MAX_VALUE / 2 &&
            bounds.outWidth / (sample * 2) >= width &&
            bounds.outHeight / (sample * 2) >= height
        ) sample *= 2
        return sample
    }

    private companion object {
        const val TAG = "PreviewFiles"
        const val STILL_HEAD_BYTES = 256 * 1024
    }
}
