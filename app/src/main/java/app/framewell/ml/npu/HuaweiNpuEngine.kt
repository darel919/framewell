package app.framewell.ml.npu

import android.content.Context
import android.util.Log
import app.framewell.device.Reading
import app.framewell.ml.InferenceRoute
import app.framewell.ml.MlEngine
import app.framewell.ml.TensorModel
import app.framewell.ml.VendorRuntime
import app.framewell.ml.reasonText
import java.io.File
import java.util.concurrent.CancellationException

private const val NPU_ASSETS = "npu"
private const val TAG = "HuaweiNpu"

internal inline fun <T> callHuawei(call: () -> T): Result<T> = try {
    Result.success(call())
} catch (cancelled: CancellationException) {
    throw cancelled
} catch (failure: Exception) {
    Result.failure(failure)
} catch (failure: LinkageError) {
    Result.failure(failure)
}

internal class NpuTensorModel(private val handle: Long) : TensorModel {
    override fun run(input: FloatArray): FloatArray = HuaweiNpuNative.run(handle, input)

    override fun close() {
        callHuawei { HuaweiNpuNative.close(handle) }.onFailure {
            Log.w(TAG, "Could not close the Huawei model", it)
        }
    }
}

internal sealed interface NpuOpening {
    data class Ready(val model: NpuTensorModel) : NpuOpening

    data class Skipped(val reason: String) : NpuOpening
}

internal class HuaweiNpuEngine(private val context: Context) : MlEngine<NpuTensorModel> {
    override fun availability(route: InferenceRoute): Reading<Unit> = when (route) {
        InferenceRoute.Npu -> VendorRuntime.npuAvailability()
        else -> Reading.Unavailable("The Huawei NPU engine runs only the NPU route")
    }

    override fun compile(route: InferenceRoute, modelPath: String): NpuTensorModel {
        val reading = availability(route)
        if (reading is Reading.Unavailable) error(reading.reason)
        return NpuTensorModel(HuaweiNpuNative.open(modelPath, File(modelPath).nameWithoutExtension))
    }

    fun open(assetName: String): NpuOpening = callHuawei {
        compile(InferenceRoute.Npu, install(assetName).path)
    }.fold({ NpuOpening.Ready(it) }, { NpuOpening.Skipped(it.reasonText()) })

    fun install(assetName: String): File {
        check(context.assets.list(NPU_ASSETS)?.contains(assetName) == true) {
            "The Huawei NPU model $assetName is not in this build"
        }
        val target = File(File(context.filesDir, NPU_ASSETS), assetName)
        if (target.isFile && target.length() == assetLength(assetName)) return target
        val directory = checkNotNull(target.parentFile)
        directory.mkdirs()
        val partial = File(directory, "$assetName.part")
        try {
            context.assets.open("$NPU_ASSETS/$assetName").use { input ->
                partial.outputStream().use { output -> input.copyTo(output) }
            }
            check(partial.renameTo(target)) { "The Huawei NPU model could not be installed" }
        } finally {
            partial.delete()
        }
        return target
    }

    private fun assetLength(assetName: String): Long? = runCatching {
        context.assets.openFd("$NPU_ASSETS/$assetName").use { it.length }
    }.getOrNull()
}
