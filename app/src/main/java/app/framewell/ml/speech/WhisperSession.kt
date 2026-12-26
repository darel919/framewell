package app.framewell.ml.speech

import com.google.ai.edge.litert.CompiledModel
import com.google.ai.edge.litert.TensorBuffer
import com.google.ai.edge.litert.TensorType
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.sqrt

internal class WhisperSession(private val model: CompiledModel) : AutoCloseable {
    private val encodeInputs: List<TensorBuffer> = model.createInputBuffers(ENCODE)
    private val encodeOutputs: List<TensorBuffer> = model.createOutputBuffers(ENCODE)
    private val decodeInputs: List<TensorBuffer> = model.createInputBuffers(DECODE)
    private val decodeOutputs: List<TensorBuffer> = model.createOutputBuffers(DECODE)
    private val tokenBuffer: TensorBuffer = decodeInputs[decodeInputs.size - 2]
    private val maskBuffer: TensorBuffer = decodeInputs[decodeInputs.size - 1]
    val tokenCount: Int = model.getInputTensorType(inputName(decodeInputs.size - 2), DECODE).elements()
    private val logitCount: Int =
        model.getOutputTensorType(OUTPUT_NAME, DECODE).elements() / tokenCount
    private var logitBytes: ByteBuffer = ByteBuffer.allocateDirect(0).order(ByteOrder.nativeOrder())

    init {
        val maskEntries = model.getInputTensorType(inputName(decodeInputs.size - 1), DECODE).elements()
        maskBuffer.writeFloat(causalMask(maskEntries))
    }

    fun encode(mel: FloatArray): List<TensorBuffer> {
        encodeInputs.first().writeFloat(mel)
        model.run(encodeInputs, encodeOutputs, ENCODE)
        return encodeOutputs
    }

    fun logitsAt(encoded: List<TensorBuffer>, tokens: IntArray, position: Int): FloatArray {
        tokenBuffer.writeInt(tokens)
        model.run(encoded + tokenBuffer + maskBuffer, decodeOutputs, DECODE)
        return readRow(decodeOutputs.first(), position)
    }

    private fun readRow(output: TensorBuffer, position: Int): FloatArray {
        val bytes = (position + 1) * logitCount * Float.SIZE_BYTES
        if (logitBytes.capacity() < bytes) {
            logitBytes = ByteBuffer.allocateDirect(bytes).order(ByteOrder.nativeOrder())
        }
        logitBytes.clear()
        logitBytes.limit(bytes)
        output.read(logitBytes)
        logitBytes.rewind()
        val floats = logitBytes.asFloatBuffer()
        floats.position(position * logitCount)
        val row = FloatArray(logitCount)
        floats.get(row)
        return row
    }

    override fun close() {
        (encodeInputs + encodeOutputs + decodeInputs + decodeOutputs).forEach { it.close() }
    }

    private companion object {
        const val ENCODE = "encode"
        const val DECODE = "decode"
        const val OUTPUT_NAME = "output_0"
        const val MASKED_IN = 0.0f
        const val MASKED_OUT = -0.7f * Float.MAX_VALUE

        fun inputName(index: Int): String = "args_$index"

        fun causalMask(entries: Int): FloatArray {
            val side = sqrt(entries.toDouble()).toInt()
            return FloatArray(entries) { index -> if (index % side <= index / side) MASKED_IN else MASKED_OUT }
        }

        fun TensorType.elements(): Int = requireNotNull(layout).dimensions.fold(1, Int::times)
    }
}
