package app.framewell.ml

import app.framewell.device.Reading
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import java.util.concurrent.CancellationException
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer

internal class RouteSelector(private val loader: RouteLoader) {
    fun select(modelId: String): RouteSelection {
        val attempts = mutableListOf<RouteAttempt>()
        var step = nextStep(attempts)
        while (step.action == RouteAction.Probe) {
            attempts += attempt(checkNotNull(step.route), modelId)
            step = nextStep(attempts)
        }
        return step.toSelection()
    }

    private fun attempt(route: InferenceRoute, modelId: String): RouteAttempt = try {
        probe(route, modelId)
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (failure: Exception) {
        RouteAttempt(route, RouteOutcome.Skipped, failure.reasonText())
    } catch (failure: LinkageError) {
        RouteAttempt(route, RouteOutcome.Skipped, failure.reasonText())
    }

    private fun probe(route: InferenceRoute, modelId: String): RouteAttempt =
        when (val availability = loader.availability(route)) {
            is Reading.Unavailable -> RouteAttempt(route, RouteOutcome.Skipped, availability.reason)
            is Reading.Available -> when (val load = loader.load(route, modelId)) {
                LoadResult.Loaded -> RouteAttempt(route, RouteOutcome.Loaded, "")
                is LoadResult.Failed -> RouteAttempt(route, RouteOutcome.Skipped, load.reason)
            }
        }
}

private fun nextStep(attempts: List<RouteAttempt>): RouteStep = askCore("diagnostics", "routeStep") {
    put("attempts", CoreJson.format.encodeToJsonElement(ListSerializer(RouteAttempt.serializer()), attempts))
}.let { CoreJson.format.decodeFromJsonElement(RouteStep.serializer(), it) }

private fun RouteStep.toSelection(): RouteSelection = when (action) {
    RouteAction.Selected -> RouteSelection.Selected(checkNotNull(route), skipped)
    RouteAction.Failed -> RouteSelection.Failed(skipped)
    RouteAction.Probe -> error("Route selection ended on a probe")
}

@Serializable
private enum class RouteOutcome { Skipped, Loaded }

@Serializable
private enum class RouteAction { Probe, Selected, Failed }

@Serializable
private data class RouteAttempt(val route: InferenceRoute, val outcome: RouteOutcome, val reason: String)

@Serializable
private data class RouteStep(
    val action: RouteAction,
    val route: InferenceRoute? = null,
    val skipped: List<SkippedRoute> = emptyList(),
)
