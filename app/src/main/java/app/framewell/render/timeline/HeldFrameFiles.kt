package app.framewell.render.timeline

import android.content.Context
import android.graphics.Bitmap
import android.media.MediaMetadataRetriever
import android.net.Uri
import java.io.File
import java.io.FileOutputStream

internal class HeldFrameFiles(context: Context) {
    private val appContext = context.applicationContext
    private val directory = File(appContext.cacheDir, "render-held").apply { mkdirs() }

    fun uri(piece: HeldPiece, source: Uri): Uri? {
        val file = File(directory, "${piece.name}.png")
        if (!file.exists() && !extract(file, source, piece.sourceUs)) return null
        return Uri.fromFile(file)
    }

    private fun extract(file: File, source: Uri, sourceUs: Long): Boolean {
        val retriever = MediaMetadataRetriever()
        val frame = try {
            retriever.setDataSource(appContext, source)
            retriever.getFrameAtTime(sourceUs, MediaMetadataRetriever.OPTION_CLOSEST)
        } catch (failure: RuntimeException) {
            null
        } finally {
            retriever.release()
        }
        val bitmap = frame ?: return false
        try {
            store(file, bitmap)
        } finally {
            bitmap.recycle()
        }
        return true
    }

    private fun store(file: File, frame: Bitmap) {
        val temporary = File(directory, file.name + ".tmp")
        FileOutputStream(temporary).use { frame.compress(Bitmap.CompressFormat.PNG, PNG_QUALITY, it) }
        check(temporary.renameTo(file)) { "Could not store held frame ${file.name}" }
    }

    private companion object {
        const val PNG_QUALITY = 100
    }
}
