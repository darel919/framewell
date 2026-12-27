package app.framewell.ml.matting

import app.framewell.device.Reading
import app.framewell.ml.InferenceRoute
import app.framewell.ml.LiteRtEngine
import app.framewell.ml.MlEngine
import com.google.ai.edge.litert.CompiledModel
import com.google.ai.edge.litert.TensorBuffer

internal class MattingInference(
    private val engine: LiteRtEngine,
    private val firstInput: FloatArray,
) : MlEngine<MattingTensors> {
    override fun availability(route: InferenceRoute): Reading<Unit> = engine.availability(route)

    override fun compile(route: InferenceRoute, modelPath: String): MattingTensors {
        val model = engine.compile(route, modelPath)
        var inputs = emptyList<TensorBuffer>()
        var outputs = emptyList<TensorBuffer>()
        try {
            inputs = model.createInputBuffers()
            outputs = model.createOutputBuffers()
            val first = infer(model, inputs, outputs, firstInput)
            return MattingTensors(model, inputs, outputs, first)
        } catch (failure: Throwable) {
            closeTensors(model, inputs, outputs)
            throw failure
        }
    }
}

internal class MattingTensors(
    private val model: CompiledModel,
    private val inputs: List<TensorBuffer>,
    private val outputs: List<TensorBuffer>,
    val first: FloatArray,
) : AutoCloseable {
    fun infer(input: FloatArray): FloatArray = infer(model, inputs, outputs, input)

    override fun close() = closeTensors(model, inputs, outputs)
}

private fun infer(
    model: CompiledModel,
    inputs: List<TensorBuffer>,
    outputs: List<TensorBuffer>,
    input: FloatArray,
): FloatArray {
    inputs.single().writeFloat(input)
    model.run(inputs, outputs)
    return outputs.single().readFloat()
}

private fun closeTensors(model: CompiledModel, inputs: List<TensorBuffer>, outputs: List<TensorBuffer>) {
    try {
        (inputs + outputs).forEach { it.close() }
    } finally {
        model.close()
    }
}
