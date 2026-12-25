package app.framewell.render.timeline

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Color
import android.net.Uri
import app.framewell.model.Generator
import app.framewell.model.GeneratorPattern
import app.framewell.render.generator.TestPattern
import java.io.File
import java.io.FileOutputStream

internal class GapImageFiles(context: Context) {
    private val directory = File(context.cacheDir, "render-gaps").apply { mkdirs() }

    fun transparent(width: Int, height: Int): Uri = image("transparent-${width}x$height", width, height) {}

    fun black(): Uri = image("black-2x2", 2, 2) { it.eraseColor(Color.BLACK) }

    fun generator(generator: Generator, width: Int, height: Int): Uri =
        image("generator-v$PATTERN_REVISION-${generatorKey(generator)}-${width}x$height", width, height) {
            for (y in 0 until height) {
                it.setPixels(TestPattern.row(generator, width, height, y), 0, width, 0, y, width, 1)
            }
        }

    private fun generatorKey(generator: Generator): String = when (generator.pattern) {
        GeneratorPattern.solid -> "solid-%08x".format(generator.colorArgb)
        else -> generator.pattern.name
    }

    private fun image(name: String, width: Int, height: Int, paint: (Bitmap) -> Unit): Uri {
        val file = File(directory, "$name.png")
        if (!file.exists()) write(file, width, height, paint)
        return Uri.fromFile(file)
    }

    private fun write(file: File, width: Int, height: Int, paint: (Bitmap) -> Unit) {
        val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        val temporary = File(directory, file.name + ".tmp")
        try {
            paint(bitmap)
            FileOutputStream(temporary).use { bitmap.compress(Bitmap.CompressFormat.PNG, PNG_QUALITY, it) }
        } finally {
            bitmap.recycle()
        }
        check(temporary.renameTo(file)) { "Could not store gap image ${file.name}" }
    }

    private companion object {
        const val PNG_QUALITY = 100
        const val PATTERN_REVISION = 2
    }
}
