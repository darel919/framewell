package app.framewell.device.pressure

import app.framewell.device.Reading
import app.framewell.ml.InferenceRoute
import app.framewell.ml.InferenceTiming
import app.framewell.ml.RouteSelection
import org.junit.Assert.assertEquals
import org.junit.Test

class NpuUseReaderTest {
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
