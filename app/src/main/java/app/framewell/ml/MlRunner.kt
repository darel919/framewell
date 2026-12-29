package app.framewell.ml

import app.framewell.device.Reading

internal interface MlEngine<M : AutoCloseable> {
    fun availability(route: InferenceRoute): Reading<Unit>

    fun compile(route: InferenceRoute, modelPath: String): M
}

internal interface TensorModel : AutoCloseable {
    fun run(input: FloatArray): FloatArray
}

internal data class MlResult<T>(val routeUsed: InferenceRoute, val value: T)

internal class MlSession<M : AutoCloseable>(
    val routeUsed: InferenceRoute,
    val skipped: List<SkippedRoute>,
    private val model: M,
) : AutoCloseable {
    fun <T> run(inference: (M) -> T): MlResult<T> = MlResult(routeUsed, inference(model))

    override fun close() = model.close()
}

internal sealed interface MlOpening<M : AutoCloseable> {
    data class Ready<M : AutoCloseable>(val session: MlSession<M>) : MlOpening<M>

    data class Unavailable<M : AutoCloseable>(val skipped: List<SkippedRoute>) : MlOpening<M>
}

internal class MlRunner<M : AutoCloseable>(private val engine: MlEngine<M>) {
    fun open(modelPath: String): MlOpening<M> {
        val loader = CompilingLoader(engine)
        val selection = RouteSelector(loader).select(modelPath)
        val model = loader.compiled
        if (selection !is RouteSelection.Selected || model == null) return MlOpening.Unavailable(selection.skipped)
        return MlOpening.Ready(MlSession(selection.routeUsed, selection.skipped, model))
    }
}

private class CompilingLoader<M : AutoCloseable>(private val engine: MlEngine<M>) : RouteLoader {
    var compiled: M? = null
        private set

    override fun availability(route: InferenceRoute): Reading<Unit> = engine.availability(route)

    override fun load(route: InferenceRoute, modelId: String): LoadResult {
        compiled = engine.compile(route, modelId)
        return LoadResult.Loaded
    }
}
