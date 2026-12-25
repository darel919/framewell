package app.framewell.device.response.policy

import app.framewell.device.PressureLevel
import app.framewell.device.response.policy.PressureResponse.LowerPreviewStep
import app.framewell.device.response.policy.PressureResponse.PauseExportAtCheckpoint
import app.framewell.device.response.policy.PressureResponse.PauseMlJobs
import app.framewell.device.response.policy.PressureResponse.SlowBackgroundWork
import org.junit.Assert.assertEquals
import org.junit.Test

class PressureResponsePolicyTest {
    @Test
    fun eachActionTriggersAtItsLevelAndReversesOnlyAfterThreeCalmSamples() {
        val policy = PressureResponsePolicy(releaseAfterCalmSamples = 3)
        val pressure = listOf(
            PressureLevel.Nominal, PressureLevel.Warn, PressureLevel.Reduce, PressureLevel.Pause,
            PressureLevel.Reduce, PressureLevel.Reduce, PressureLevel.Reduce,
            PressureLevel.Warn, PressureLevel.Warn, PressureLevel.Warn,
            PressureLevel.Nominal, PressureLevel.Nominal, PressureLevel.Nominal,
        )
        val all = setOf(SlowBackgroundWork, LowerPreviewStep, PauseMlJobs, PauseExportAtCheckpoint)
        val reduced = setOf(SlowBackgroundWork, LowerPreviewStep, PauseMlJobs)
        val warned = setOf(SlowBackgroundWork)
        val expected = listOf<Set<PressureResponse>>(
            emptySet(), warned, reduced, all,
            all, all, reduced,
            reduced, reduced, warned,
            warned, warned, emptySet(),
        )

        assertEquals(expected, pressure.map(policy::onSample))
    }

    @Test
    fun flappingAroundAThresholdNeverReversesAnAction() {
        val policy = PressureResponsePolicy(releaseAfterCalmSamples = 3)
        val flapping = List(6) { index -> if (index % 2 == 0) PressureLevel.Reduce else PressureLevel.Nominal }
        val reduced = setOf(SlowBackgroundWork, LowerPreviewStep, PauseMlJobs)

        assertEquals(List(6) { reduced }, flapping.map(policy::onSample))
    }
}
