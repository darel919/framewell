package app.framewell.diagnostics

import kotlinx.serialization.Serializable

@Serializable
enum class ExitCause { CLEAN_SHUTDOWN, JAVA_CRASH, NATIVE_CRASH, ANR, LOW_MEMORY, USER_STOPPED, UNKNOWN }

internal val ExitCause.isAppFault: Boolean
    get() = this == ExitCause.JAVA_CRASH || this == ExitCause.NATIVE_CRASH || this == ExitCause.ANR
