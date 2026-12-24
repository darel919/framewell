package app.framewell.diagnostics

import android.app.ApplicationExitInfo
import android.os.Build
import kotlinx.serialization.Serializable

@Serializable
enum class ExitCause { CLEAN_SHUTDOWN, JAVA_CRASH, NATIVE_CRASH, ANR, LOW_MEMORY, USER_STOPPED, UNKNOWN }

internal fun classifyExit(crashMarkerPresent: Boolean, reason: Int?, clean: Boolean): ExitCause = when {
    crashMarkerPresent -> ExitCause.JAVA_CRASH
    reason == ApplicationExitInfo.REASON_CRASH -> ExitCause.JAVA_CRASH
    reason == ApplicationExitInfo.REASON_CRASH_NATIVE -> ExitCause.NATIVE_CRASH
    reason == ApplicationExitInfo.REASON_ANR -> ExitCause.ANR
    reason == ApplicationExitInfo.REASON_LOW_MEMORY -> ExitCause.LOW_MEMORY
    isUserStop(reason) -> ExitCause.USER_STOPPED
    clean -> ExitCause.CLEAN_SHUTDOWN
    else -> ExitCause.UNKNOWN
}

private fun isUserStop(reason: Int?): Boolean =
    reason == ApplicationExitInfo.REASON_USER_REQUESTED ||
        (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE && reason == ApplicationExitInfo.REASON_USER_STOPPED)
