package app.framewell.device.benchmark

import org.junit.Assert.assertEquals
import org.junit.Test

class BenchmarkRulesTest {
    @Test
    fun cheapTracksStopAtTheTrackCap() {
        assertEquals(8, BenchmarkRules.audioTrackBudget(0.001f))
    }

    @Test
    fun measuredCostSetsTheBudgetWithSafetyHeadroom() {
        assertEquals(2, BenchmarkRules.audioTrackBudget(0.125f))
    }

    @Test
    fun unmeasuredOrCostlyTracksKeepOneTrack() {
        assertEquals(1, BenchmarkRules.audioTrackBudget(null))
        assertEquals(1, BenchmarkRules.audioTrackBudget(1f))
    }
}
