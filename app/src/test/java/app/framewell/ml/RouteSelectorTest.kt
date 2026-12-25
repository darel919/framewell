package app.framewell.ml

import app.framewell.device.Reading
import org.junit.Assert.assertEquals
import org.junit.Test

class RouteSelectorTest {
    @Test
    fun usesNpuWhenItLoads() {
        val loader = FakeRouteLoader()

        val selection = RouteSelector(loader).select("model-a")

        assertEquals(RouteSelection.Selected(InferenceRoute.Npu, emptyList()), selection)
        assertEquals(listOf(InferenceRoute.Npu), loader.loadAttempts)
    }

    @Test
    fun fallsBackStepByStepFromNpuToGpuToCpu() {
        val loader = FakeRouteLoader(
            availabilityOf = { route ->
                if (route == InferenceRoute.Npu) Reading.Unavailable("No NPU runtime") else Reading.Available(Unit)
            },
            loadOf = { route ->
                if (route == InferenceRoute.Gpu) LoadResult.Failed("GPU delegate rejected model") else LoadResult.Loaded
            },
        )

        val selection = RouteSelector(loader).select("model-a")

        assertEquals(
            RouteSelection.Selected(
                routeUsed = InferenceRoute.Cpu,
                skipped = listOf(
                    SkippedRoute(InferenceRoute.Npu, "No NPU runtime"),
                    SkippedRoute(InferenceRoute.Gpu, "GPU delegate rejected model"),
                ),
            ),
            selection,
        )
        assertEquals(listOf(InferenceRoute.Gpu, InferenceRoute.Cpu), loader.loadAttempts)
    }

    @Test
    fun reportsEveryRouteWhenAllFailIncludingThrownErrors() {
        val loader = FakeRouteLoader(
            availabilityOf = { route ->
                if (route == InferenceRoute.Npu) Reading.Unavailable("No NPU runtime") else Reading.Available(Unit)
            },
            loadOf = { route ->
                if (route == InferenceRoute.Gpu) LoadResult.Failed("GPU delegate rejected model") else error("CPU runtime crashed")
            },
        )

        val selection = RouteSelector(loader).select("model-a")

        assertEquals(
            RouteSelection.Failed(
                listOf(
                    SkippedRoute(InferenceRoute.Npu, "No NPU runtime"),
                    SkippedRoute(InferenceRoute.Gpu, "GPU delegate rejected model"),
                    SkippedRoute(InferenceRoute.Cpu, "CPU runtime crashed"),
                ),
            ),
            selection,
        )
    }
}
