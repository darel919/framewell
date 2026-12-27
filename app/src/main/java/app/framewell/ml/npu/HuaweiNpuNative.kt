package app.framewell.ml.npu

internal object HuaweiNpuNative {
    external fun open(modelPath: String, modelName: String): Long

    external fun inputCount(handle: Long): Int

    external fun run(handle: Long, input: FloatArray): FloatArray

    external fun close(handle: Long)

    external fun version(): String
}
