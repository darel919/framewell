package app.framewell.color.autocorrect

internal object AutoColorAnalyzer {
    private const val SIGNAL_PERCENTILE = 0.99f
    private const val MIN_SIGNAL = 0.02f
    private const val LOW_LIGHT_MEDIAN = 0.2f
    private const val CLIPPED_FRACTION = 0.01f

    fun analyze(frames: List<IntArray>): AutoColorOutcome {
        if (frames.isEmpty()) return AutoColorOutcome.NoFrames
        val balance = GrayWorld.estimate(frames)
        val histogram = LumaHistogram.balanced(frames, balance)
        if (histogram.total == 0 || histogram.percentile(SIGNAL_PERCENTILE) < MIN_SIGNAL) {
            return AutoColorOutcome.NoSignal
        }
        val levels = LevelsSolver.solve(histogram)
        return AutoColorOutcome.Corrected(
            correction = ColorCorrection.of(balance, levels),
            warnings = warningsOf(histogram, frames),
        )
    }

    private fun warningsOf(histogram: LumaHistogram, frames: List<IntArray>): Set<AutoColorWarning> = buildSet {
        if (histogram.median() < LOW_LIGHT_MEDIAN) add(AutoColorWarning.LowLight)
        if (Clipping.fraction(frames) > CLIPPED_FRACTION) add(AutoColorWarning.Clipping)
    }
}
