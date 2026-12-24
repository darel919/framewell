package app.framewell.render.visual

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Typeface
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import app.framewell.model.TextStyle
import app.framewell.render.OutputFormat

internal object TextBitmapRenderer {
    fun render(style: TextStyle, output: OutputFormat, scale: Float): Bitmap {
        val bitmap = Bitmap.createBitmap(output.width, output.height, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap)
        canvas.drawColor(style.backgroundArgb.toInt())
        val layout = layout(style, output.width, scale)
        val left = (style.x + 1f) / 2f * output.width - layout.width / 2f
        val top = (1f - style.y) / 2f * output.height - layout.height / 2f
        canvas.translate(left, top)
        layout.draw(canvas)
        return bitmap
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
