package app.framewell.ml

import android.os.Build
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.json.put

internal object VendorRuntime {
    fun npuReason(): String {
        val library = CoreJson.string(askCore(OP_TYPE, "vendorLibrary") {})
        val failure = loadFailure(library, System::loadLibrary)
        return CoreJson.string(askCore(OP_TYPE, "vendorStatus") {
            put("error", failure)
            put("manufacturer", Build.SOC_MANUFACTURER)
            put("model", Build.SOC_MODEL)
        })
    }

    internal fun loadFailure(library: String, load: (String) -> Unit): String? = try {
        load(library)
        null
    } catch (failure: Exception) {
        failure.reasonText()
    } catch (failure: LinkageError) {
        failure.reasonText()
    }

    private const val OP_TYPE = "diagnostics"
}
