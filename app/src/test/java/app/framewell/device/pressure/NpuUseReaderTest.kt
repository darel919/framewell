package app.framewell.device.pressure

import app.framewell.device.Reading
import app.framewell.ml.InferenceRoute
import app.framewell.ml.InferenceTiming
import app.framewell.ml.RouteSelection
import org.junit.Assert.assertEquals
import org.junit.Test

class NpuUseReaderTest {
    @Test
    fun reportsNpuBusyShareWhenNpuIsTheSelectedRoute() {
        val timing = InferenceTiming(startedAtMs = 0L, windowMs = 10_000L)
        timing.record(startMs = 0L, endMs = 5_000L)
        val selection = RouteSelection.Selected(InferenceRoute.Npu, emptyList())

        assertEquals(Reading.Available(50f), NpuUseReader.read(selection, timing, nowMs = 10_000L))
    }

    @Test
    fun reportsNoNpuRouteWhenInferenceRunsOnAnotherRoute() {
        val timing = InferenceTiming(startedAtMs = 0L)
        val selection = RouteSelection.Selected(InferenceRoute.Gpu, emptyList())

        assertEquals(
            Reading.Unavailable("no NPU route"),
            NpuUseReader.read(selection, timing, nowMs = 10_000L),
        )
    }
}
