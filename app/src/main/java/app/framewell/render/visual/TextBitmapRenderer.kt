package app.framewell.render.visual

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Typeface
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import androidx.annotation.Keep
import app.framewell.engine.CoreJson
import app.framewell.model.TextStyle

internal object TextBitmapRenderer {
    private const val BACKDROP_PADDING_RATIO = 0.25f

    @Keep
    @JvmStatic
    fun pixels(styleJson: String, width: Int, height: Int, scale: Float): IntArray {
        val style = CoreJson.format.decodeFromString(TextStyle.serializer(), styleJson)
        val bitmap = render(style, width, height, scale)
        return try {
            IntArray(width * height).also { bitmap.getPixels(it, 0, width, 0, 0, width, height) }
        } finally {
            bitmap.recycle()
        }
    }

    fun render(style: TextStyle, width: Int, height: Int, scale: Float): Bitmap {
        val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap)
        val layout = layout(style, width, scale)
        val left = (style.x + 1f) / 2f * width - layout.width / 2f
        val top = (1f - style.y) / 2f * height - layout.height / 2f
        canvas.translate(left, top)
        drawBackdrop(canvas, layout, style, scale)
        layout.draw(canvas)
        return bitmap
    }

    private fun drawBackdrop(canvas: Canvas, layout: StaticLayout, style: TextStyle, scale: Float) {
        if (style.backgroundArgb == 0L) return
        val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = style.backgroundArgb.toInt() }
        val padding = style.size * scale * BACKDROP_PADDING_RATIO
        for (line in 0 until layout.lineCount) {
            canvas.drawRect(
                layout.getLineLeft(line) - padding,
                layout.getLineTop(line).toFloat(),
                layout.getLineRight(line) + padding,
                layout.getLineBottom(line).toFloat(),
                paint,
            )
        }
    }

    private fun layout(style: TextStyle, width: Int, scale: Float): StaticLayout {
        val paint = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
            color = style.colorArgb.toInt()
            textSize = style.size * scale
            typeface = if (style.bold) Typeface.DEFAULT_BOLD else Typeface.DEFAULT
        }
        return StaticLayout.Builder.obtain(style.content, 0, style.content.length, paint, width)
            .setAlignment(Layout.Alignment.ALIGN_CENTER)
            .build()
    }
}
