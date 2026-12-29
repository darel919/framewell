package app.framewell.ui.viewer.guides

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import app.framewell.ui.viewer.overlay.pictureRect
import kotlin.math.roundToInt

private val GuideStroke = 1.dp
private val SafeZoneColor = Color(0xFFFFD60A)
private val CaptionSafeColor = Color.White.copy(alpha = 0.85f)
private val CoverCropColor = Color(0xFF5AC8FA)
private val CenterColor = Color.White.copy(alpha = 0.5f)
private val CaptionSafeDash = PathEffect.dashPathEffect(floatArrayOf(12f, 8f), 0f)

@Composable
fun GuideOverlay(guides: GuideSettings, projectWidth: Int, projectHeight: Int, modifier: Modifier = Modifier) {
    if (!guides.anyShown) return
    Canvas(modifier.fillMaxSize()) {
        val viewport = IntSize(size.width.roundToInt(), size.height.roundToInt())
        drawGuides(guides, pictureRect(viewport, projectWidth, projectHeight))
    }
}

private fun DrawScope.drawGuides(guides: GuideSettings, picture: Rect) {
    drawSafeZone(guides.safeZone, picture)
    if (guides.captionSafe) drawFrame(insetRect(picture, CaptionSafeInsets), CaptionSafeColor, CaptionSafeDash)
    if (guides.coverCrop) drawFrame(coverCropRect(picture, COVER_CROP_ASPECT), CoverCropColor)
    if (guides.centerGuides) drawCenter(picture)
}

private fun DrawScope.drawSafeZone(zone: SafeZone, picture: Rect) {
    val insets = zone.insets ?: return
    val frame = zone.frameAspect?.let { coverCropRect(picture, it) } ?: picture
    drawFrame(insetRect(frame, insets), SafeZoneColor)
}

private fun DrawScope.drawFrame(rect: Rect, color: Color, pathEffect: PathEffect? = null) {
    drawRect(
        color = color,
        topLeft = rect.topLeft,
        size = rect.size,
        style = Stroke(width = GuideStroke.toPx(), pathEffect = pathEffect),
    )
}

private fun DrawScope.drawCenter(picture: Rect) {
    val strokeWidth = GuideStroke.toPx()
    drawLine(
        color = CenterColor,
        start = Offset(picture.center.x, picture.top),
        end = Offset(picture.center.x, picture.bottom),
        strokeWidth = strokeWidth,
    )
    drawLine(
        color = CenterColor,
        start = Offset(picture.left, picture.center.y),
        end = Offset(picture.right, picture.center.y),
        strokeWidth = strokeWidth,
    )
}
