package app.framewell.ml

import app.framewell.device.Reading

internal class RouteSelector(private val loader: RouteLoader) {
    fun select(modelId: String): RouteSelection {
        val skipped = mutableListOf<SkippedRoute>()
        for (route in InferenceRoute.entries) {
            when (val result = attempt(route, modelId)) {
                LoadResult.Loaded -> return RouteSelection.Selected(route, skipped.toList())
                is LoadResult.Failed -> skipped += SkippedRoute(route, result.reason)
            }
        }
        return RouteSelection.Failed(skipped.toList())
    }

    private fun attempt(route: InferenceRoute, modelId: String): LoadResult = try {
        when (val availability = loader.availability(route)) {
            is Reading.Unavailable -> LoadResult.Failed(availability.reason)
            is Reading.Available -> loader.load(route, modelId)
        }
    } catch (failure: Exception) {
        LoadResult.Failed(failure.reasonText())
    } catch (failure: LinkageError) {
        LoadResult.Failed(failure.reasonText())
    }
}
