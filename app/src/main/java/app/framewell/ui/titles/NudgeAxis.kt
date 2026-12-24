package app.framewell.ui.titles

import androidx.compose.ui.graphics.vector.ImageVector
import kotlin.math.pow
import kotlin.math.roundToInt

internal class NudgeAxis(
    private val range: ClosedFloatingPointRange<Float>,
    private val step: Float,
    private val digits: Int,
    val decrease: ImageVector,
    val increase: ImageVector,
) {
    fun nudged(value: Float, direction: Int): Float = roundToDigits((value + direction * step).coerceIn(range))

    fun parse(input: String): Float? = input
        .replace(',', '.')
        .toFloatOrNull()
        ?.takeIf { it.isFinite() }
        ?.coerceIn(range)

    fun format(value: Float): String = "%.${digits}f".format(value)

    private fun roundToDigits(value: Float): Float {
        val scale = 10f.pow(digits)
        return (value * scale).roundToInt() / scale
    }
}
