package app.framewell.ml

import android.os.Build
import android.util.Log
import app.framewell.device.Reading
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.ml.npu.HuaweiNpuNative
import app.framewell.ml.npu.callHuawei
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.put

internal object VendorRuntime {
    fun npuAvailability(): Reading<Unit> {
        val soc = gate("vendorSoc") {
            put("manufacturer", Build.SOC_MANUFACTURER)
            put("model", Build.SOC_MODEL)
        }
        if (!soc.allowed) return Reading.Unavailable(soc.reason)
        val library = CoreJson.string(askCore(OP_TYPE, "vendorLibrary") {})
        val failure = loadFailure(library, System::loadLibrary)
        val version = if (failure == null) versionOrNull() else null
        val bridge = gate("vendorBridge") {
            put("error", failure)
            put("version", version)
        }
        if (!bridge.allowed) return Reading.Unavailable(bridge.reason)
        Log.i("HuaweiNpu", "${soc.reason}. ${bridge.reason}")
        return Reading.Available(Unit)
    }

    internal fun loadFailure(library: String, load: (String) -> Unit): String? = try {
        load(library)
        null
    } catch (failure: Exception) {
        failure.reasonText()
    } catch (failure: LinkageError) {
        failure.reasonText()
    }

    private fun versionOrNull(): String? = callHuawei { HuaweiNpuNative.version() }.getOrNull()

    private fun gate(op: String, fields: JsonObjectBuilder.() -> Unit): NpuGate =
        CoreJson.format.decodeFromJsonElement(NpuGate.serializer(), askCore(OP_TYPE, op, fields))

    private const val OP_TYPE = "diagnostics"
}

@Serializable
private data class NpuGate(val allowed: Boolean, val reason: String)
