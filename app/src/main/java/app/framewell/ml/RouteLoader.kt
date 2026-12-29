package app.framewell.ml

import app.framewell.device.Reading

internal interface RouteLoader {
    fun availability(route: InferenceRoute): Reading<Unit>

    fun load(route: InferenceRoute, modelId: String): LoadResult
}

internal sealed interface LoadResult {
    data object Loaded : LoadResult

    data class Failed(val reason: String) : LoadResult
}

internal fun Throwable.reasonText(): String = message ?: javaClass.simpleName
