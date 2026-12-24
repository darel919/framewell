package app.framewell.export

import android.app.ForegroundServiceStartNotAllowedException
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.Uri
import android.os.Build
import android.os.IBinder
import android.util.Log
import app.framewell.device.PressureSampler
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

class ExportService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val notifier by lazy { ExportNotifier(this) }
    private val wakeLock by lazy { WakeLockGuard(this) }
    private val pendingStore by lazy { PendingExportStore(this) }
    private var run: Job? = null
    private var timedOut = false

    override fun onCreate() {
        super.onCreate()
        notifier.createChannel()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_CANCEL) cancelByUser() else startRun()
        return START_NOT_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onTimeout(startId: Int, fgsType: Int) {
        timedOut = true
        run?.cancel()
        stopSelf()
    }

    override fun onDestroy() {
        scope.cancel()
        super.onDestroy()
    }

    private fun startRun() {
        promoteToForeground()
        if (run?.isActive == true) return
        timedOut = false
        ExportStatus.busy = true
        publish(ExportState.Idle)
        run = scope.launch { execute() }
    }

    private suspend fun execute() {
        val sampler = PressureSampler(this).also { it.start(scope) }
        wakeLock.hold()
        try {
            val job = withContext(Dispatchers.IO) { pendingStore.load() }
            if (job != null) {
                settle(ExportPipeline(this, job, sampler.pressure, wakeLock, this::publish).run())
            }
        } finally {
            sampler.stop()
            wakeLock.release()
            ExportStatus.busy = false
            if (timedOut) publish(ExportState.Paused(TIMEOUT_REASON))
            stopForegroundAndSelf()
        }
    }

    private suspend fun settle(outcome: ExportState) {
        if (outcome is ExportState.Failed) discardDestination()
        if (!outcome.keepsJob()) pendingStore.clear()
        publish(outcome)
    }

    private fun ExportState.keepsJob(): Boolean = this is ExportState.Paused || this is ExportState.Blocked

    private fun publish(state: ExportState) {
        ExportStatus.publish(state)
        if (state is ExportState.Running && ExportStatus.busy) wakeLock.hold()
        notifier.update(state)
    }

    private fun cancelByUser() {
        scope.launch {
            run?.cancelAndJoin()
            withContext(Dispatchers.IO) { discardPending() }
            publish(ExportState.Idle)
            stopForegroundAndSelf()
        }
    }

    private suspend fun discardDestination() = withContext(Dispatchers.IO) {
        pendingStore.load()?.let { job -> discardOutput(job) }
    }

    private fun discardOutput(job: PendingExport) {
        runCatching {
            val folder = job.destination
            if (folder == null) {
                GalleryPublisher(this).discardPending(job.mediaUri?.let(Uri::parse))
            } else {
                DestinationCopier(contentResolver).discard(Uri.parse(folder))
            }
        }.onFailure { Log.w(TAG, "Could not remove the unpublished output", it) }
    }

    private fun discardPending() {
        pendingStore.load()?.let { job ->
            discardOutput(job)
            job.workspaceKey?.let { key -> ExportWorkspace(workspaceRoot(this), key).delete() }
        }
        pendingStore.clear()
    }

    private fun promoteToForeground() {
        val notification = notifier.preparing()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.VANILLA_ICE_CREAM) {
            startForeground(NOTIFICATION_ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROCESSING)
        } else {
            startForeground(NOTIFICATION_ID, notification)
        }
    }

    private fun stopForegroundAndSelf() {
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    companion object {
        val state: StateFlow<ExportState> = ExportStatus.state

        fun start(
            context: Context,
            projectDir: File,
            sequenceId: String,
            preset: ExportPreset,
            destination: Uri?,
            audioOnly: Boolean = false,
            videoBitrate: Int = preset.videoBitrate,
            range: ExportRange? = null,
        ) {
            check(!ExportStatus.busy) { "An export is already running." }
            require(destination != null || !audioOnly) { "Audio-only exports need a folder." }
            destination?.let { keepWriteAccess(context, it) }
            val job = PendingExport(
                projectDir = projectDir.path,
                sequenceId = sequenceId,
                presetId = preset.id,
                destination = destination?.toString(),
                audioOnly = audioOnly,
                videoBitrate = videoBitrate,
                startUs = range?.startUs ?: 0L,
                endUs = range?.endUs,
            )
            PendingExportStore(context).save(job)
            startInForeground(context)
        }

        private fun keepWriteAccess(context: Context, destination: Uri) {
            val flags = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
            runCatching { context.contentResolver.takePersistableUriPermission(destination, flags) }
                .onFailure { Log.w(TAG, "Destination access will not survive a restart", it) }
        }

        fun cancel(context: Context) {
            context.startService(cancelIntent(context))
        }

        fun resumePending(context: Context) {
            if (ExportStatus.busy || PendingExportStore(context).load() == null) return
            startInForeground(context)
        }

        suspend fun retryBlocked(context: Context) {
            if (ExportStatus.busy || ExportStatus.state.value !is ExportState.Blocked) return
            val job = withContext(Dispatchers.IO) { PendingExportStore(context).load() } ?: return
            val still = withContext(Dispatchers.IO) { OriginalsPreflight(context.contentResolver).stillMissing(job.waiting) }
            if (still.isEmpty()) startInForeground(context) else ExportStatus.publish(ExportState.Blocked(still.map { it.name }))
        }

        internal fun cancelIntent(context: Context): Intent =
            Intent(context, ExportService::class.java).setAction(ACTION_CANCEL)

        private fun startInForeground(context: Context) {
            try {
                context.startForegroundService(Intent(context, ExportService::class.java))
            } catch (refused: ForegroundServiceStartNotAllowedException) {
                ExportStatus.publish(ExportState.Paused("Open Framewell to resume the export."))
            }
        }

        private const val TAG = "ExportService"
        private const val ACTION_CANCEL = "app.framewell.export.CANCEL"
        private const val TIMEOUT_REASON = "Android paused the background export. Open Framewell to continue."
    }
}
