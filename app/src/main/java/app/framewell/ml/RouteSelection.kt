package app.framewell.ml

internal sealed interface RouteSelection {
    val skipped: List<SkippedRoute>

    data class Selected(
        val routeUsed: InferenceRoute,
        override val skipped: List<SkippedRoute>,
    ) : RouteSelection

    data class Failed(override val skipped: List<SkippedRoute>) : RouteSelection
}

internal data class SkippedRoute(val route: InferenceRoute, val reason: String)
