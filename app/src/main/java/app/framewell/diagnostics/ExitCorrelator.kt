package app.framewell.diagnostics

import android.app.ApplicationExitInfo
import android.os.Build
import app.framewell.media.writeAtomically
import java.io.File
import java.io.IOException
import java.nio.file.Files
import kotlinx.serialization.SerializationException

internal class ExitCorrelator(
    private val exits: ExitReader,
    private val crashes: JsonFile<CrashMarker>,
    private val lastExit: JsonFile<LastExit>,
    private val traceFile: File,
    private val log: DiagnosticLog,
) {
    fun correlate(previous: SessionMarker, previousBreadcrumbs: Breadcrumbs?): LastExit {
        val crash = crashFor(previous.sessionId)
        val info = exits.recordFor(previous.pid, previous.startedAt)
        val trace = traceOf(info)
        val cause = classifyExit(
            ExitEvidence(
                uncaughtMarker = crash != null,
                reason = info?.reason,
                cleanShutdown = previous.clean,
                apiLevel = Build.VERSION.SDK_INT,
            ),
        )
        val earlier = readOrNull("Last exit") { lastExit.read() }
        persistTrace(trace)
        val sessionBreadcrumbs =
            crash?.breadcrumbs ?: previousBreadcrumbs?.takeIf { it.sessionId == previous.sessionId }
        val result = LastExit(
            cause = cause,
            sessionId = previous.sessionId,
            startedAt = previous.startedAt,
            reason = info?.reason,
            exitedAt = info?.timestamp,
            status = info?.status,
            importance = info?.importance,
            description = Redactor.redact(info?.description.orEmpty()),
            hasTrace = trace != null,
            breadcrumbs = sessionBreadcrumbs,
            consecutiveLowMemoryExits = nextLowMemoryStreak(cause, earlier),
            consecutiveAppFaults = nextAppFaultStreak(cause, earlier, sessionBreadcrumbs?.openedProject == true),
        )
        lastExit.write(result)
        log.record(LogLevel.INFO, SUBSYSTEM, "Previous session ended: ${cause.name}")
        return result
    }

    private fun crashFor(sessionId: String): CrashMarker? =
        readOrNull("Crash marker") { crashes.read() }?.takeIf { it.sessionId == sessionId }

    private fun traceOf(info: ApplicationExitInfo?): String? = try {
        info?.let(exits::trace)?.let(Redactor::redact)
    } catch (failure: IOException) {
        log.record(LogLevel.WARN, SUBSYSTEM, "Exit trace unreadable: $failure")
        null
    }

    private fun <T> readOrNull(name: String, read: () -> T?): T? = try {
        read()
    } catch (failure: IOException) {
        logUnreadable(name, failure)
        null
    } catch (failure: SerializationException) {
        logUnreadable(name, failure)
        null
    }

    private fun logUnreadable(name: String, failure: Exception) {
        log.record(LogLevel.WARN, SUBSYSTEM, "$name unreadable: $failure")
    }

    private fun persistTrace(trace: String?) {
        if (trace == null) {
            Files.deleteIfExists(traceFile.toPath())
        } else {
            traceFile.writeAtomically { it.writeText(trace) }
        }
    }

    private companion object {
        const val SUBSYSTEM = "session"
    }
}
