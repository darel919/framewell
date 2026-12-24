package app.framewell.ui.grade

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size

internal fun Size.toPixel(point: CurvePoint): Offset = Offset(point.x * width, (1f - point.y) * height)

internal fun Size.toCurve(pixel: Offset): CurvePoint = CurvePoint(
    x = (pixel.x / width).coerceIn(0f, 1f),
    y = (1f - pixel.y / height).coerceIn(0f, 1f),
)

internal fun nearestPoint(points: List<CurvePoint>, canvas: Size, touch: Offset, slopPx: Float): Int? {
    if (canvas.width <= 0f) return null
    return points.indices
        .map { index -> index to (canvas.toPixel(points[index]) - touch).getDistance() }
        .minByOrNull { it.second }
        ?.takeIf { it.second <= slopPx }
        ?.first
}
