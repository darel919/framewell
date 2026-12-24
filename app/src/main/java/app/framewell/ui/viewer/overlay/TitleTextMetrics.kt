package app.framewell.ui.viewer.overlay

import android.graphics.Paint
import android.graphics.Typeface
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import app.framewell.model.TextStyle
import kotlin.math.roundToInt

internal object TitleTextMetrics {
    fun measure(style: TextStyle, picture: Rect, projectHeight: Int): Size {
        val textSizePx = style.size * picture.height / projectHeight.coerceAtLeast(1)
        val layout = layout(style, picture.width.roundToInt().coerceAtLeast(1), textSizePx)
        val widest = (0 until layout.lineCount).maxOfOrNull { layout.getLineWidth(it) } ?: 0f
        return Size(widest, layout.height.toFloat())
    }

    private fun layout(style: TextStyle, width: Int, textSizePx: Float): StaticLayout {
        val paint = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
            textSize = textSizePx
            typeface = if (style.bold) Typeface.DEFAULT_BOLD else Typeface.DEFAULT
        }
        return StaticLayout.Builder.obtain(style.content, 0, style.content.length, paint, width)
            .setAlignment(Layout.Alignment.ALIGN_CENTER)
            .build()
    }
}
