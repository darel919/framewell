package app.framewell.device.pressure

import app.framewell.device.EstimateConfidence

internal object TimeToFailureConfidence {
    fun of(estimates: List<Float?>): EstimateConfidence {
        val run = estimates.takeLastWhile { it != null }.filterNotNull()
        return when {
            run.isEmpty() -> EstimateConfidence.None
            run.size < MIN_STABLE_ESTIMATES -> EstimateConfidence.Low
            run.max() <= run.min() * MAX_STABLE_SPREAD -> EstimateConfidence.High
            else -> EstimateConfidence.Medium
        }
    }

    private const val MIN_STABLE_ESTIMATES = 3
    private const val MAX_STABLE_SPREAD = 1.25f
}
