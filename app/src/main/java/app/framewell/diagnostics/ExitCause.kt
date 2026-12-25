package app.framewell.diagnostics

import app.framewell.engine.askCore
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

@Serializable
enum class ExitCause { CLEAN_SHUTDOWN, JAVA_CRASH, NATIVE_CRASH, ANR, LOW_MEMORY, USER_STOPPED, UNKNOWN }

internal val ExitCause.isAppFault: Boolean
    get() = askCore("diagnostics", "isAppFault") { put("cause", name) }.jsonPrimitive.boolean
