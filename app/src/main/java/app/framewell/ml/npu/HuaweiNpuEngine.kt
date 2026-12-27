package app.framewell.ml.npu

import android.content.Context
import app.framewell.device.Reading
import app.framewell.ml.InferenceRoute
import app.framewell.ml.MlEngine
import app.framewell.ml.TensorModel
import app.framewell.ml.VendorRuntime
import app.framewell.ml.reasonText
import java.io.File

private const val NPU_ASSETS = "npu"

internal class NpuTensorModel(private val handle: Long, val inputCount: Int) : TensorModel {
    override fun run(input: FloatArray): FloatArray = HuaweiNpuNative.run(handle, input)

    override fun close() = HuaweiNpuNative.close(handle)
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
        val handle = HuaweiNpuNative.open(modelPath, File(modelPath).nameWithoutExtension)
        val model = try {
            NpuTensorModel(handle, HuaweiNpuNative.inputCount(handle))
        } catch (failure: Throwable) {
            HuaweiNpuNative.close(handle)
            throw failure
        }
        try {
            val probe = model.run(FloatArray(model.inputCount))
            check(probe.all { it.isFinite() }) { "The Huawei NPU returned values that are not finite" }
        } catch (failure: Throwable) {
            model.close()
            throw failure
        }
        return model
    }

    fun open(assetName: String): NpuOpening = try {
        NpuOpening.Ready(compile(InferenceRoute.Npu, install(assetName).path))
    } catch (failure: Exception) {
        NpuOpening.Skipped(failure.reasonText())
    } catch (failure: LinkageError) {
        NpuOpening.Skipped(failure.reasonText())
    }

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
