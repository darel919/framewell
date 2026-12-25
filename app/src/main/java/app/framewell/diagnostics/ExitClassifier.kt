package app.framewell.diagnostics

import android.app.ApplicationExitInfo
import android.os.Build

internal data class ExitEvidence(
    val uncaughtMarker: Boolean,
    val reason: Int?,
    val cleanShutdown: Boolean,
    val apiLevel: Int,
)

internal fun classifyExit(evidence: ExitEvidence): ExitCause = when {
    evidence.reason == ApplicationExitInfo.REASON_CRASH -> ExitCause.JAVA_CRASH
    evidence.reason == ApplicationExitInfo.REASON_CRASH_NATIVE -> ExitCause.NATIVE_CRASH
    evidence.reason == ApplicationExitInfo.REASON_ANR -> ExitCause.ANR
    evidence.reason == ApplicationExitInfo.REASON_LOW_MEMORY -> ExitCause.LOW_MEMORY
    isUserStop(evidence.reason, evidence.apiLevel) -> ExitCause.USER_STOPPED
    evidence.uncaughtMarker -> ExitCause.JAVA_CRASH
    evidence.cleanShutdown -> ExitCause.CLEAN_SHUTDOWN
    else -> ExitCause.UNKNOWN
}

private fun isUserStop(reason: Int?, apiLevel: Int): Boolean =
    reason == ApplicationExitInfo.REASON_USER_REQUESTED ||
        (apiLevel >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE && reason == ApplicationExitInfo.REASON_USER_STOPPED)
