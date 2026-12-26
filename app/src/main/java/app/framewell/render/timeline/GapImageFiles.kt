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
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.put

@Serializable
internal data class GapImage(val name: String, val width: Int, val height: Int)

internal class GapImageFiles(context: Context) {
    private val directory = File(context.cacheDir, "render-gaps").apply { mkdirs() }

    fun transparent(width: Int, height: Int): Uri = image(describe("transparent", width, height)) {}

    fun black(): Uri = image(describe("black", 0, 0)) { it.eraseColor(Color.BLACK) }

    fun black(width: Int, height: Int): Uri =
        image(GapImage("black-${width}x$height", width, height)) { it.eraseColor(Color.BLACK) }

    fun generator(generator: Generator, width: Int, height: Int): Uri =
        image(describe("generator", width, height, generator)) {
            val spec = CoreJson.format.encodeToString(Generator.serializer(), generator)
            it.setPixels(GeneratorNative.pixels(spec, width, height), 0, width, 0, 0, width, height)
        }

    private fun describe(kind: String, width: Int, height: Int, generator: Generator? = null): GapImage {
        val reply = askCore("render", "gapImage") {
            put("kind", kind)
            put("width", width)
            put("height", height)
            put("generator", generator?.let { CoreJson.format.encodeToJsonElement(Generator.serializer(), it) } ?: JsonNull)
        }
        return CoreJson.format.decodeFromJsonElement(GapImage.serializer(), reply)
    }

    private fun image(gap: GapImage, paint: (Bitmap) -> Unit): Uri {
        val file = File(directory, "${gap.name}.png")
        if (!file.exists()) write(file, gap.width, gap.height, paint)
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
