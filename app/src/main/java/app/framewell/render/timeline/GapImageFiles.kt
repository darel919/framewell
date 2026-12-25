package app.framewell.render.timeline

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Color
import android.net.Uri
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Generator
import app.framewell.render.generator.GeneratorNative
import java.io.File
import java.io.FileOutputStream
import kotlinx.serialization.json.content
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class GapImageFiles(context: Context) {
    private val directory = File(context.cacheDir, "render-gaps").apply { mkdirs() }

    fun transparent(width: Int, height: Int): Uri = image("transparent-${width}x$height", width, height) {}

    fun black(): Uri = image("black-2x2", 2, 2) { it.eraseColor(Color.BLACK) }

    fun generator(generator: Generator, width: Int, height: Int): Uri =
        image(generatorName(generator, width, height), width, height) {
            val spec = CoreJson.format.encodeToString(Generator.serializer(), generator)
            it.setPixels(GeneratorNative.pixels(spec, width, height), 0, width, 0, 0, width, height)
        }

    private fun generatorName(generator: Generator, width: Int, height: Int): String =
        askCore("reference", "generatorCacheName") {
            put("generator", CoreJson.format.encodeToJsonElement(Generator.serializer(), generator))
            put("width", width)
            put("height", height)
        }.jsonPrimitive.content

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
    }
}
