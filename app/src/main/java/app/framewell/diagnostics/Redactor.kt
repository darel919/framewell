package app.framewell.diagnostics

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.json.put

internal object Redactor {
    private const val FAILSAFE = "<redacted>"

    fun redact(text: String): String = try {
        CoreJson.string(askCore("diagnostics", "redact") { put("text", text) })
    } catch (failure: Throwable) {
        FAILSAFE
    }
}
