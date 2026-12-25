package app.framewell.ml

import kotlinx.serialization.Serializable

internal sealed interface RouteSelection {
    val skipped: List<SkippedRoute>

    data class Selected(
        val routeUsed: InferenceRoute,
        override val skipped: List<SkippedRoute>,
    ) : RouteSelection

    data class Failed(override val skipped: List<SkippedRoute>) : RouteSelection
}

@Serializable
internal data class SkippedRoute(val route: InferenceRoute, val reason: String)
