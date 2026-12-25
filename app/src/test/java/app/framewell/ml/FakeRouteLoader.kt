package app.framewell.ml

import app.framewell.device.Reading

internal class FakeRouteLoader(
    private val availabilityOf: (InferenceRoute) -> Reading<Unit> = { Reading.Available(Unit) },
    private val loadOf: (InferenceRoute) -> LoadResult = { LoadResult.Loaded },
) : RouteLoader {
    val loadAttempts = mutableListOf<InferenceRoute>()

    override fun availability(route: InferenceRoute): Reading<Unit> = availabilityOf(route)

    override fun load(route: InferenceRoute, modelId: String): LoadResult {
        loadAttempts += route
        return loadOf(route)
    }
}
