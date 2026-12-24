package app.framewell.color.autocorrect

import kotlin.math.ln

internal class Levels(val black: Float, val white: Float, val gamma: Float)

internal object LevelsSolver {
    private const val LOW_PERCENTILE = 0.01f
    private const val HIGH_PERCENTILE = 0.99f
    private const val BLACK_DEADBAND = 0.03f
    private const val MAX_BLACK = 0.25f
    private const val WHITE_DEADBAND = 0.03f
    private const val MIN_WHITE = 0.7f
    private const val MID_BAND_LOW = 0.35f
    private const val MID_BAND_HIGH = 0.55f
    private const val MIN_GAMMA = 0.5f
    private const val MAX_GAMMA = 2f
    private const val MIN_MAPPED = 1f / 255f

    fun solve(histogram: LumaHistogram): Levels {
        val black = (histogram.percentile(LOW_PERCENTILE) - BLACK_DEADBAND).coerceIn(0f, MAX_BLACK)
        val white = (histogram.percentile(HIGH_PERCENTILE) + WHITE_DEADBAND).coerceIn(MIN_WHITE, 1f)
        val mapped = ((histogram.median() - black) / (white - black)).coerceIn(MIN_MAPPED, 1f)
        return Levels(black = black, white = white, gamma = exposureGamma(mapped))
    }

    private fun exposureGamma(mapped: Float): Float {
        val target = mapped.coerceIn(MID_BAND_LOW, MID_BAND_HIGH)
        return (ln(mapped) / ln(target)).coerceIn(MIN_GAMMA, MAX_GAMMA)
    }
}
