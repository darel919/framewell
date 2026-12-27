package app.framewell.ml.matting

import app.framewell.device.Reading
import app.framewell.engine.NativeCore
import app.framewell.ml.InferenceRoute
import app.framewell.ml.LiteRtEngine
import app.framewell.ml.MlEngine
import app.framewell.ml.TensorModel
import app.framewell.ml.npu.HuaweiNpuEngine
import app.framewell.ml.npu.NpuOpening
import app.framewell.ml.npu.NpuTensorModel
import app.framewell.ml.npu.callHuawei
import com.google.ai.edge.litert.CompiledModel
import com.google.ai.edge.litert.TensorBuffer

internal const val MATTING_NPU_MODEL = "selfie.om"

internal class NpuRunFailure(cause: Throwable) : Exception(cause)

internal class MattingInference(
    private val engine: LiteRtEngine,
    private val npu: HuaweiNpuEngine,
    private val npuAllowed: Boolean,
    private val inputFor: (InferenceRoute) -> FloatArray,
) : MlEngine<MattingTensors> {
    override fun availability(route: InferenceRoute): Reading<Unit> = when {
        route != InferenceRoute.Npu -> engine.availability(route)
        !npuAllowed -> Reading.Unavailable("The NPU route failed earlier in this matte")
        else -> npu.availability
    }

    override fun compile(route: InferenceRoute, modelPath: String): MattingTensors {
        val model: TensorModel = if (route == InferenceRoute.Npu) {
            when (val opening = npu.open(MATTING_NPU_MODEL)) {
                is NpuOpening.Ready -> NpuMattingModel(opening.model)
                is NpuOpening.Skipped -> error(opening.reason)
            }
        } else {
            liteRtModel(engine.compile(route, modelPath))
        }
        return try {
            val first = model.run(inputFor(route))
            if (route == InferenceRoute.Npu) {
                check(NativeCore.npuOutputAgrees(reference(modelPath), first)) {
                    "The Huawei NPU mask did not match the CPU mask"
                }
            }
            MattingTensors(model, first)
        } catch (failure: Throwable) {
            model.close()
            throw failure
        }
    }

    private fun reference(modelPath: String): FloatArray =
        liteRtModel(engine.compile(InferenceRoute.Cpu, modelPath)).use { it.run(inputFor(InferenceRoute.Cpu)) }
}

internal class MattingTensors(private val model: TensorModel, val first: FloatArray) : AutoCloseable {
    fun infer(input: FloatArray): FloatArray = model.run(input)

    override fun close() = model.close()
}

private class NpuMattingModel(private val model: NpuTensorModel) : TensorModel {
    override fun run(input: FloatArray): FloatArray =
        callHuawei { model.run(input) }.getOrElse { throw NpuRunFailure(it) }

    override fun close() = model.close()
}

private class LiteRtTensorModel(
    private val model: CompiledModel,
    private val inputs: List<TensorBuffer>,
    private val outputs: List<TensorBuffer>,
) : TensorModel {
    override fun run(input: FloatArray): FloatArray {
        inputs.single().writeFloat(input)
        model.run(inputs, outputs)
        return outputs.single().readFloat()
    }

    override fun close() = closeTensors(model, inputs, outputs)
}

private fun liteRtModel(model: CompiledModel): TensorModel {
    var inputs = emptyList<TensorBuffer>()
    var outputs = emptyList<TensorBuffer>()
    try {
        inputs = model.createInputBuffers()
        outputs = model.createOutputBuffers()
        return LiteRtTensorModel(model, inputs, outputs)
    } catch (failure: Throwable) {
        closeTensors(model, inputs, outputs)
        throw failure
    }
}

private fun closeTensors(model: CompiledModel, inputs: List<TensorBuffer>, outputs: List<TensorBuffer>) {
    try {
        (inputs + outputs).forEach { it.close() }
    } finally {
        model.close()
    }
}
