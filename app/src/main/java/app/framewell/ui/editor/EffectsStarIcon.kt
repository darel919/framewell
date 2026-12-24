package app.framewell.ui.editor

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.unit.dp

private const val STAR_PATH = "M12 17.27L18.18 21l-1.64-7.03L22 9.24l-7.19-.61L12 2 9.19 8.63 2 9.24l5.46 4.73L5.82 21z"
private const val ICON_VIEWPORT = 24f

private val STAR_GRADIENT = listOf(
    Color(0xFFFFD60A),
    Color(0xFFFF9F0A),
    Color(0xFFFF375F),
    Color(0xFFBF5AF2),
    Color(0xFF0A84FF),
)

val EffectsStarIcon: ImageVector by lazy {
    ImageVector.Builder(
        name = "EffectsStar",
        defaultWidth = 24.dp,
        defaultHeight = 24.dp,
        viewportWidth = ICON_VIEWPORT,
        viewportHeight = ICON_VIEWPORT,
    ).addPath(
        pathData = addPathNodes(STAR_PATH),
        fill = Brush.linearGradient(
            colors = STAR_GRADIENT,
            start = Offset.Zero,
            end = Offset(ICON_VIEWPORT, ICON_VIEWPORT),
        ),
    ).build()
}
