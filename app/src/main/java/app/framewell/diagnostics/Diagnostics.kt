package app.framewell.diagnostics

import android.app.ActivityManager
import android.app.Application
import android.net.Uri
import android.os.Build
import android.os.Process
import app.framewell.device.installedBuildId
import java.io.IOException
import java.nio.file.Files
import java.util.UUID
import java.util.concurrent.Executors
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.flow.Flow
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
    private val breadcrumbFile = JsonFile(layout.breadcrumbs, Breadcrumbs.serializer())
    private val writer: CoroutineDispatcher = Executors.newSingleThreadExecutor { task ->
        Thread(task, WRITER_NAME).apply { isDaemon = true }
    }.asCoroutineDispatcher()
    private val scope = CoroutineScope(
        SupervisorJob() + Dispatchers.IO + CoroutineExceptionHandler { _, error ->
            log.record(LogLevel.ERROR, SUBSYSTEM, error.toString())
        },
    )
    private val breadcrumbs = BreadcrumbStore(
        file = breadcrumbFile,
        initial = Breadcrumbs(buildId = installedBuildId(application), sessionId = sessionId),
        scope = scope,
        writer = writer,
        log = log,
    )
    private val watchdog = HeartbeatWatchdog(log, scope)
    private val correlator = ExitCorrelator(
        exits = ExitReader(application.getSystemService(ActivityManager::class.java), application.packageName),
        crashes = crashFile,
        lastExit = lastExitFile,
        traceFile = layout.exitTrace,
        log = log,
    )
    private val exporter = DiagnosticsExport(application, layout, ring, breadcrumbs, sessionId, lastExitFile)
    private val exitCorrelation = CompletableDeferred<LastExit?>()
    private var session = SessionMarker(sessionId, Process.myPid(), System.currentTimeMillis(), clean = false)

    fun start(exportPhases: Flow<ExportPhase>) {
        ring.recover(DiagnosticsPolicy.cutoffAt(System.currentTimeMillis()))
        val initial = session
        scope.launch(writer) { beginSession(initial) }
        scope.launch { exportPhases.collect { phase -> breadcrumbs.update { it.copy(exportPhase = phase) } } }
        CrashHandler(crashFile, breadcrumbs).install()
        application.registerActivityLifecycleCallbacks(
            ForegroundTracker(
                onForegroundChanged = ::onForegroundChanged,
                onActivityOpened = { markSession(clean = false) },
                onAllActivitiesClosed = { markSession(clean = true) },
            ),
        )
        log.record(LogLevel.INFO, SUBSYSTEM, "Session started on ${Build.MODEL}, API ${Build.VERSION.SDK_INT}")
    }

    private fun beginSession(initial: SessionMarker) {
        val previous = guarded("Previous session read") { sessionFile.read() }
        val previousBreadcrumbs = guarded("Previous breadcrumbs read") { breadcrumbFile.read() }
        guarded("Session marker write") { sessionFile.write(initial) }
        breadcrumbs.begin()
        correlatePrevious(previous, previousBreadcrumbs)
    }

    suspend fun awaitPreviousExit(): LastExit? = exitCorrelation.await()

    fun record(level: LogLevel, subsystem: String, message: String) {
        log.record(level, subsystem, message)
    }

    fun lastExit(): LastExit? = guarded("Last exit read") { lastExitFile.read() }

    fun projectOpened(projectId: String, sequenceId: String) {
        breadcrumbs.update { it.copy(projectId = projectId, sequenceId = sequenceId, revision = 0L, openedProject = true) }
    }

    fun projectAcknowledged(sequenceId: String) {
        breadcrumbs.update { it.copy(sequenceId = sequenceId, revision = it.revision + 1) }
    }

    fun projectClosed() {
        breadcrumbs.update { it.copy(projectId = null, sequenceId = null, revision = 0L) }
    }

    fun exportStarted(jobId: String, sequenceId: String) {
        breadcrumbs.update { it.copy(jobId = jobId, sequenceId = sequenceId) }
    }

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

    private fun correlatePrevious(previous: SessionMarker?, previousBreadcrumbs: Breadcrumbs?) {
        if (previous == null) {
            exitCorrelation.complete(null)
            return
        }
        scope.launch {
            try {
                exitCorrelation.complete(correlator.correlate(previous, previousBreadcrumbs))
            } finally {
                exitCorrelation.complete(null)
            }
        }
    }

    private fun onForegroundChanged(foreground: Boolean) {
        log.record(LogLevel.INFO, LIFECYCLE, if (foreground) "Foreground" else "Background")
        watchdog.setForeground(foreground)
        publishForeground(foreground)
    }

    private fun markSession(clean: Boolean) {
        if (session.clean == clean) return
        session = session.copy(clean = clean)
        persistSession(session)
    }

    private fun persistSession(marker: SessionMarker) {
        scope.launch(writer) { guarded("Session marker write") { sessionFile.write(marker) } }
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
        const val WRITER_NAME = "framewell-diagnostics-state"
    }
}
