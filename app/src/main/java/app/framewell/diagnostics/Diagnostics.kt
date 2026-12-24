package app.framewell.diagnostics

import android.app.ActivityManager
import android.app.Application
import android.net.Uri
import android.os.Build
import android.os.Process
import java.io.IOException
import java.nio.file.Files
import java.util.UUID
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import kotlinx.serialization.SerializationException

class Diagnostics(
    private val application: Application,
    private val publishForeground: (Boolean) -> Unit,
) {
    private val layout = DiagnosticsLayout(application.filesDir)
    private val ring = LogRing(layout.logDirectory)
    private val sessionId = UUID.randomUUID().toString()
    private val log = DiagnosticLog(ring, sessionId)
    private val sessionFile = JsonFile(layout.session, SessionMarker.serializer())
    private val crashFile = JsonFile(layout.crash, CrashMarker.serializer())
    private val lastExitFile = JsonFile(layout.lastExit, LastExit.serializer())
    private val scope = CoroutineScope(
        SupervisorJob() + Dispatchers.IO + CoroutineExceptionHandler { _, error ->
            log.record(LogLevel.ERROR, SUBSYSTEM, error.toString())
        },
    )
    private val watchdog = HeartbeatWatchdog(log, scope)
    private val correlator = ExitCorrelator(
        exits = ExitReader(application.getSystemService(ActivityManager::class.java), application.packageName),
        crashes = crashFile,
        lastExit = lastExitFile,
        traceFile = layout.exitTrace,
        log = log,
    )
    private val exporter = DiagnosticsExport(application, layout, ring, sessionId, lastExitFile)
    private var session = SessionMarker(sessionId, Process.myPid(), System.currentTimeMillis(), clean = false)

    fun start() {
        guarded("Log recovery") { ring.recover(System.currentTimeMillis() - DiagnosticsPolicy.RETENTION_MILLIS) }
        val previous = guarded("Previous session read") { sessionFile.read() }
        guarded("Session marker write") { sessionFile.write(session) }
        CrashHandler(sessionId, crashFile).install()
        application.registerActivityLifecycleCallbacks(
            ForegroundTracker(
                onForegroundChanged = ::onForegroundChanged,
                onActivityOpened = { markSession(clean = false) },
                onAllActivitiesClosed = { markSession(clean = true) },
            ),
        )
        log.record(LogLevel.INFO, SUBSYSTEM, "Session started on ${Build.MODEL}, API ${Build.VERSION.SDK_INT}")
        previous?.let { prior -> scope.launch { correlator.correlate(prior) } }
    }

    fun record(level: LogLevel, subsystem: String, message: String) {
        log.record(level, subsystem, message)
    }

    fun lastExit(): LastExit? = lastExitFile.read()

    fun exportTo(destination: Uri) {
        val output = application.contentResolver.openOutputStream(destination, "wt")
            ?: throw IOException("Diagnostics destination cannot be opened")
        output.use(exporter::writeTo)
    }

    fun clear() {
        ring.clear()
        crashFile.delete()
        lastExitFile.delete()
        Files.deleteIfExists(layout.exitTrace.toPath())
        log.record(LogLevel.INFO, SUBSYSTEM, "Logs cleared")
    }

    private fun onForegroundChanged(foreground: Boolean) {
        log.record(LogLevel.INFO, LIFECYCLE, if (foreground) "Foreground" else "Background")
        watchdog.setForeground(foreground)
        publishForeground(foreground)
    }

    private fun markSession(clean: Boolean) {
        if (session.clean == clean) return
        session = session.copy(clean = clean)
        guarded("Session marker write") { sessionFile.write(session) }
    }

    private inline fun <T> guarded(description: String, block: () -> T): T? = try {
        block()
    } catch (error: IOException) {
        report(description, error)
        null
    } catch (error: SerializationException) {
        report(description, error)
        null
    }

    private fun report(description: String, error: Exception) {
        log.record(LogLevel.ERROR, SUBSYSTEM, "$description failed: $error")
    }

    private companion object {
        const val SUBSYSTEM = "diagnostics"
        const val LIFECYCLE = "lifecycle"
    }
}
