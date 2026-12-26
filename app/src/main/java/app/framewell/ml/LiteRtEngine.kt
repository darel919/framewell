package app.framewell.ml

import android.content.Context
import app.framewell.device.Reading
import com.google.ai.edge.litert.Accelerator
import com.google.ai.edge.litert.CompiledModel
import com.google.ai.edge.litert.Environment

internal class LiteRtEngine(context: Context) : MlEngine<CompiledModel>, AutoCloseable {
    private val appContext = context.applicationContext
    private val environment = lazy { Environment.create(appContext) }

    override fun availability(route: InferenceRoute): Reading<Unit> =
        if (route.accelerator() in environment.value.getAvailableAccelerators()) {
            Reading.Available(Unit)
        } else {
            Reading.Unavailable(unavailableReason(route))
        }

    override fun compile(route: InferenceRoute, modelPath: String): CompiledModel {
        val options = CompiledModel.Options(route.accelerator())
        val model = CompiledModel.create(modelPath, options, environment.value)
        if (route != InferenceRoute.Cpu && !model.isNonCpuFullyAccelerated()) {
            model.close()
            error("Model does not run fully on ${route.tag}")
        }
        return model
    }

    override fun close() {
        if (environment.isInitialized()) environment.value.close()
    }
}

private fun unavailableReason(route: InferenceRoute): String = when (route) {
    InferenceRoute.Npu -> "LiteRT offers no NPU accelerator on this device. The Huawei NPU route needs Huawei's SDK, which is not integrated"
    else -> "LiteRT offers no ${route.tag} accelerator on this device"
}

private fun InferenceRoute.accelerator(): Accelerator = when (this) {
    InferenceRoute.Npu -> Accelerator.NPU
    InferenceRoute.Gpu -> Accelerator.GPU
    InferenceRoute.Cpu -> Accelerator.CPU
}
