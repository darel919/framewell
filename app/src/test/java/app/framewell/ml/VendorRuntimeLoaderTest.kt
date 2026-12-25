package app.framewell.ml

import app.framewell.device.Reading
import org.junit.Assert.assertEquals
import org.junit.Test

class VendorRuntimeLoaderTest {
    @Test
    fun absentVendorRuntimeFallsBackToGpu() {
        val vendor = VendorRuntimeLoader("libvendor-npu.so") { throw UnsatisfiedLinkError("library not found") }
        val loader = FakeRouteLoader(
            availabilityOf = { route ->
                if (route == InferenceRoute.Npu) vendor.load() else Reading.Available(Unit)
            },
        )

        val selection = RouteSelector(loader).select("model-a")

        assertEquals(
            RouteSelection.Selected(
                routeUsed = InferenceRoute.Gpu,
                skipped = listOf(
                    SkippedRoute(
                        InferenceRoute.Npu,
                        "Vendor runtime libvendor-npu.so is not available: library not found",
                    ),
                ),
            ),
            selection,
        )
    }
}
