package app.framewell.diagnostics

import android.app.ApplicationExitInfo
import org.junit.Assert.assertEquals
import org.junit.Test

class ExitClassifierTest {
    @Test
    fun javaCrashReasonIsReportedAsJavaCrash() {
        assertEquals(ExitCause.JAVA_CRASH, classify(reason = ApplicationExitInfo.REASON_CRASH))
    }

    @Test
    fun nativeCrashReasonIsReportedAsNativeCrash() {
        assertEquals(ExitCause.NATIVE_CRASH, classify(reason = ApplicationExitInfo.REASON_CRASH_NATIVE))
    }

    @Test
    fun anrReasonIsReportedAsAnr() {
        assertEquals(ExitCause.ANR, classify(reason = ApplicationExitInfo.REASON_ANR))
    }

    @Test
    fun lowMemoryReasonIsReportedAsLowMemory() {
        assertEquals(ExitCause.LOW_MEMORY, classify(reason = ApplicationExitInfo.REASON_LOW_MEMORY))
    }

    @Test
    fun userRequestedStopIsReportedAsUserStopped() {
        assertEquals(ExitCause.USER_STOPPED, classify(reason = ApplicationExitInfo.REASON_USER_REQUESTED))
    }

    @Test
    fun forceStopIsReportedAsUserStoppedOnApi34AndLater() {
        assertEquals(ExitCause.USER_STOPPED, classify(reason = ApplicationExitInfo.REASON_USER_STOPPED, apiLevel = 34))
    }

    @Test
    fun forceStopIsNotClaimedOnEarlierApiLevels() {
        assertEquals(ExitCause.UNKNOWN, classify(reason = ApplicationExitInfo.REASON_USER_STOPPED, apiLevel = 33))
    }

    @Test
    fun uncaughtMarkerWithoutSystemReasonIsJavaCrash() {
        assertEquals(ExitCause.JAVA_CRASH, classify(uncaughtMarker = true))
    }

    @Test
    fun closedSessionWithoutSystemReasonEndedNormally() {
        assertEquals(ExitCause.CLEAN_SHUTDOWN, classify(cleanShutdown = true))
    }

    @Test
    fun closedSessionKeepsItsLabelWhenTheSystemReapsTheCachedProcess() {
        assertEquals(
            ExitCause.CLEAN_SHUTDOWN,
            classify(reason = ApplicationExitInfo.REASON_SIGNALED, cleanShutdown = true),
        )
    }

    @Test
    fun exitWithoutEvidenceIsUnknown() {
        assertEquals(ExitCause.UNKNOWN, classify())
    }

    @Test
    fun signalWithoutACleanCloseIsUnknownAndNotClaimedAsForceStop() {
        assertEquals(ExitCause.UNKNOWN, classify(reason = ApplicationExitInfo.REASON_SIGNALED))
    }

    private fun classify(
        reason: Int? = null,
        uncaughtMarker: Boolean = false,
        cleanShutdown: Boolean = false,
        apiLevel: Int = 34,
    ): ExitCause = classifyExit(
        ExitEvidence(
            uncaughtMarker = uncaughtMarker,
            reason = reason,
            cleanShutdown = cleanShutdown,
            apiLevel = apiLevel,
        ),
    )
}
