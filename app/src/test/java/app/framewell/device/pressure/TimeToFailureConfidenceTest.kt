package app.framewell.device.pressure

import app.framewell.device.EstimateConfidence
import org.junit.Assert.assertEquals
import org.junit.Test

class TimeToFailureConfidenceTest {
    @Test
    fun steadyEstimatesAcrossThreeSamplesAreHighConfidence() {
        assertEquals(EstimateConfidence.High, TimeToFailureConfidence.of(listOf(40f, 41f, 39.5f)))
    }

    @Test
    fun aSingleFreshEstimateIsOnlyLowConfidence() {
        assertEquals(EstimateConfidence.Low, TimeToFailureConfidence.of(listOf(null, 12f)))
    }
}
