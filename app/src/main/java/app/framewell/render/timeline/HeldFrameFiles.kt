package app.framewell.render.timeline

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.MediaMetadataRetriever
import android.net.Uri
import java.io.File
import java.io.FileOutputStream
import java.io.IOException

internal class HeldFrameFiles(context: Context) {
    private val appContext = context.applicationContext
    private val directory = File(appContext.cacheDir, "render-held").apply { mkdirs() }

    fun uri(piece: HeldPiece, source: Uri): Uri? {
        val file = File(directory, "${piece.name}.png")
        if (!isDecodable(file)) {
            file.delete()
            if (!extract(file, piece, source)) return null
        }
        if (!isDecodable(file)) return null
        return Uri.fromFile(file)
    }

    private fun extract(file: File, piece: HeldPiece, source: Uri): Boolean {
        val retriever = MediaMetadataRetriever()
        val frame = try {
            retriever.setDataSource(appContext, source)
            retriever.getFrameAtTime(piece.sourceUs, MediaMetadataRetriever.OPTION_CLOSEST)
        } catch (failure: IOException) {
            null
        } catch (failure: RuntimeException) {
            null
        } finally {
            runCatching { retriever.release() }
        }
        val bitmap = frame ?: return false
        return try {
            store(file, bitmap)
        } finally {
            bitmap.recycle()
        }
    }

    private fun isDecodable(file: File): Boolean {
        if (!file.isFile || file.length() == 0L) return false
        val decoded = BitmapFactory.decodeFile(file.path) ?: return false
        decoded.recycle()
        return true
    }

    private fun store(file: File, frame: Bitmap): Boolean {
        val temporary = File(directory, "${file.name}.${Thread.currentThread().id}.tmp")
        return try {
            val compressed = FileOutputStream(temporary).use { output ->
                frame.compress(Bitmap.CompressFormat.PNG, PNG_QUALITY, output)
            }
            if (!compressed || !isDecodable(temporary)) {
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

    private companion object {
        const val PNG_QUALITY = 100
    }
}
