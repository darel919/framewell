package app.framewell.ml

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class InferenceTimingTest {
    @Test
    fun reportsBusyShareOfTheWindowAndDropsRunsOutsideIt() {
        val timing = InferenceTiming(startedAtMs = 0L, windowMs = 10_000L)
        timing.record(startMs = 1_000L, endMs = 4_000L)
        timing.record(startMs = 20_000L, endMs = 22_000L)

        val busy = requireNotNull(timing.busyPercent(nowMs = 25_000L))

        assertEquals(20.0, busy.toDouble(), 0.001)
    }

    @Test
    fun reportsNoShareUntilTimeHasElapsedSinceStart() {
        val timing = InferenceTiming(startedAtMs = 5_000L)
        timing.record(startMs = 5_000L, endMs = 6_000L)

        assertNull(timing.busyPercent(nowMs = 5_000L))
    }
}
