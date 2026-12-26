package app.framewell.render.timeline

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.ColorSpace
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.os.Build
import java.io.File
import java.io.FileOutputStream
import java.io.IOException

internal class HeldFrameFiles(context: Context) {
    private val appContext = context.applicationContext
    private val directory = File(appContext.cacheDir, "render-held").apply { mkdirs() }

    fun uri(piece: HeldPiece, source: Uri): Uri? {
        val file = File(directory, "${piece.name}.png")
        if (!hasRequiredPrecision(file, piece.precision)) {
            file.delete()
            if (!extract(file, piece, source)) return null
        }
        if (!hasRequiredPrecision(file, piece.precision)) return null
        return Uri.fromFile(file)
    }

    private fun extract(file: File, piece: HeldPiece, source: Uri): Boolean {
        val retriever = MediaMetadataRetriever()
        val frame = try {
            retriever.setDataSource(appContext, source)
            frameAt(retriever, piece)
        } catch (failure: IOException) {
            null
        } catch (failure: RuntimeException) {
            null
        } finally {
            runCatching { retriever.release() }
        }
        val bitmap = frame ?: return false
        return try {
            if (!hasRequiredPrecision(bitmap, piece.precision)) return false
            store(file, bitmap, piece.precision)
        } finally {
            bitmap.recycle()
        }
    }

    private fun frameAt(retriever: MediaMetadataRetriever, piece: HeldPiece): Bitmap? {
        if (piece.precision == "sdr8") {
            return retriever.getFrameAtTime(piece.sourceUs, MediaMetadataRetriever.OPTION_CLOSEST)
        }
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O_MR1) return null
        val media = piece.segment.media
        if (media.width <= 0 || media.height <= 0) return null
        val params = MediaMetadataRetriever.BitmapParams().apply {
            preferredConfig = Bitmap.Config.RGBA_F16
        }
        return retriever.getScaledFrameAtTime(
            piece.sourceUs,
            MediaMetadataRetriever.OPTION_CLOSEST,
            media.width,
            media.height,
            params,
        )
    }

    private fun hasRequiredPrecision(file: File, precision: String): Boolean {
        if (!file.isFile || file.length() == 0L) return false
        val preferredConfig = if (precision == "sdr8") Bitmap.Config.ARGB_8888 else Bitmap.Config.RGBA_F16
        val options = BitmapFactory.Options().apply { inPreferredConfig = preferredConfig }
        val decoded = BitmapFactory.decodeFile(file.path, options) ?: return false
        return try {
            hasRequiredPrecision(decoded, precision)
        } finally {
            decoded.recycle()
        }
    }

    private fun hasRequiredPrecision(bitmap: Bitmap, precision: String): Boolean {
        if (precision == "sdr8") return true
        if (bitmap.config != Bitmap.Config.RGBA_F16) return false
        val colorSpace = bitmap.colorSpace ?: return false
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE) return false
        return when (precision) {
            "pq" -> colorSpace.id == ColorSpace.get(ColorSpace.Named.BT2020_PQ).id
            "hlg" -> colorSpace.id == ColorSpace.get(ColorSpace.Named.BT2020_HLG).id
            else -> true
        }
    }

    private fun store(file: File, frame: Bitmap, precision: String): Boolean {
        val temporary = File(directory, "${file.name}.${Thread.currentThread().id}.tmp")
        return try {
            val compressed = FileOutputStream(temporary).use { output ->
                frame.compress(Bitmap.CompressFormat.PNG, PNG_QUALITY, output)
            }
            if (!compressed || !preservesFrame(temporary, frame, precision)) {
                temporary.delete()
                return false
            }
            val saved = temporary.renameTo(file)
            if (!saved) temporary.delete()
            saved
        } catch (failure: IOException) {
            temporary.delete()
            false
        } catch (failure: RuntimeException) {
            temporary.delete()
            false
        }
    }

    private fun preservesFrame(file: File, source: Bitmap, precision: String): Boolean {
        val preferredConfig = if (precision == "sdr8") Bitmap.Config.ARGB_8888 else Bitmap.Config.RGBA_F16
        val options = BitmapFactory.Options().apply { inPreferredConfig = preferredConfig }
        val decoded = BitmapFactory.decodeFile(file.path, options) ?: return false
        return try {
            if (!hasRequiredPrecision(decoded, precision)) return false
            if (precision == "sdr8") return true
            source.colorSpace?.id == decoded.colorSpace?.id
        } finally {
            decoded.recycle()
        }
    }

    private companion object {
        const val PNG_QUALITY = 100
    }
}
