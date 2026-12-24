package app.framewell.render.timeline

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Color
import android.net.Uri
import java.io.File
import java.io.FileOutputStream

internal class GapImageFiles(context: Context) {
    private val directory = File(context.cacheDir, "render-gaps").apply { mkdirs() }

    fun transparent(width: Int, height: Int): Uri = image("transparent-${width}x$height", width, height, opaque = false)

    fun black(): Uri = image("black-2x2", 2, 2, opaque = true)

    private fun image(name: String, width: Int, height: Int, opaque: Boolean): Uri {
        val file = File(directory, "$name.png")
        if (!file.exists()) write(file, width, height, opaque)
        return Uri.fromFile(file)
    }

    private fun write(file: File, width: Int, height: Int, opaque: Boolean) {
        val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        if (opaque) bitmap.eraseColor(Color.BLACK)
        val temporary = File(directory, file.name + ".tmp")
        try {
            FileOutputStream(temporary).use { bitmap.compress(Bitmap.CompressFormat.PNG, PNG_QUALITY, it) }
        } finally {
            bitmap.recycle()
        }
        check(temporary.renameTo(file)) { "Could not store gap image ${file.name}" }
    }

    private companion object {
        const val PNG_QUALITY = 100
    }
}
