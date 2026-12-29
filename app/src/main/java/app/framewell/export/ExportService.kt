package app.framewell.export

import android.app.ForegroundServiceStartNotAllowedException
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.Uri
import android.os.Build
import android.os.IBinder
import android.provider.DocumentsContract
import android.util.Log
import app.framewell.FramewellApp
import app.framewell.R
import app.framewell.device.PressureSampler
import java.io.File
import java.io.IOException
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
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
    private var stoppingByCommand = false

    override fun onCreate() {
        super.onCreate()
        notifier.createChannel()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_CANCEL -> cancelByUser(all = false)
            ACTION_CANCEL_ALL -> cancelByUser(all = true)
            ACTION_DISCARD_IMAGE -> discardImageJob()
            else -> startRun(intent?.action)
        }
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

    private fun startRun(action: String?) {
        promoteToForeground()
        if (run?.isActive == true || stoppingByCommand) return
        timedOut = false
        ExportStatus.busy = true
        publish(ExportState.Idle)
        run = scope.launch { execute(action) }
    }

    private suspend fun execute(initialAction: String?) {
        val sampler = PressureSampler(this).also { it.start(scope) }
        wakeLock.hold()
        var pipelineResult: ExportState? = null
        var imageJob = false
        var queued: PendingExport? = null
        var action = initialAction
        try {
            while (true) {
                val job = withContext(Dispatchers.IO) { pendingJob(action) } ?: break
                action = null
                imageJob = job.imageDepth != null
                queued = job.takeIf { it.queueJobId != null }
                pipelineResult = null
                val outcome = if (imageJob) {
                    publish(ExportState.Running(0f, null, null, 0, 0, previewAvailable = false, imageSequence = true))
                    ImageSequenceExport(this, job).run(::publish)
                } else {
                    withContext(Dispatchers.IO) { removeStaleWorkspaces(this@ExportService, job) }
                    ExportPipeline(this, job, sampler.pressure, wakeLock, this::publish).run()
                }
                pipelineResult = withContext(Dispatchers.IO) { settleJob(job, outcome) }
                queued = null
                if (stoppingByCommand || job.queueJobId == null) break
            }
        } finally {
            sampler.stop()
            wakeLock.release()
            ExportStatus.busy = false
            val abandoned = withContext(NonCancellable + Dispatchers.IO) {
                queued?.takeIf { !stoppingByCommand }?.let(::abandonQueued)
            }
            if (abandoned == null) timeoutPauseOf(this@ExportService, timedOut, pipelineResult)?.let { publish(it.copy(imageSequence = imageJob)) }
            if (!stoppingByCommand) {
                stopForegroundAndSelf(keepNotification = (pipelineResult as? ExportState.Paused)?.failure != null)
            }
        }
    }

    private fun pendingJob(action: String?): PendingExport? {
        val job = pendingStore.load() ?: return queueNext()
        if (job.imageDepth != null) {
            if (job.imageHold == null) return job
            if (action != ACTION_RETRY) {
                publish(ExportState.Paused(job.imageHold, held = job.imageHeld, imageSequence = true))
                return null
            }
            return job
        }
        val plan = resumePlanOf(
            failed = job.failure != null,
            software = job.software,
            softwareRequested = action == ACTION_SOFTWARE,
        )
        if (!plan.clearsFailure) return job
        val retry = job.copy(software = plan.software, failure = null)
        pendingStore.save(retry)
        return retry
    }

    private fun queueNext(): PendingExport? = runCatching { ExportQueue(this).takeNext() }
        .getOrElse { failure ->
            Log.w(TAG, "Could not start the next queued export", failure)
            publish(ExportState.Failed(getString(R.string.export_queue_unreadable)))
            null
        }

    private fun settleJob(job: PendingExport, outcome: ExportState): ExportState =
        if (job.queueJobId != null) settleQueued(job, outcome) else settle(outcome)

    private fun settle(outcome: ExportState): ExportState {
        val settlement = settlementOf(outcome)
        val pending = pendingStore.load()
        if (pending?.imageDepth != null) {
            if (outcome is ExportState.Paused) rememberImagePause(pending, outcome)
            if (outcome is ExportState.Done && pendingStore.clear()) deleteWorkspaceOf(this, pending)
        } else {
            if (settlement.discardsOutput) pending?.let(::discardUnpublishedOutput)
            if (!settlement.keepsJob) pendingStore.clear()
            if (outcome is ExportState.Done) pending?.let { deleteWorkspaceOf(this, it) }
        }
        publish(outcome)
        return outcome
    }

    private fun settleQueued(job: PendingExport, outcome: ExportState): ExportState {
        val current = pendingStore.load()?.takeIf { it.jobId == job.jobId } ?: job
        val terminal = runCatching { ExportQueue(this).settle(current, outcome) }
            .getOrElse { failure ->
                Log.w(TAG, "Could not record the queued export", failure)
                ExportState.Failed(getString(R.string.export_queue_unreadable))
            }
        pendingStore.clear()
        publish(terminal)
        return terminal
    }

    private fun abandonQueued(job: PendingExport): ExportState =
        settleQueued(job, ExportState.Failed(getString(R.string.export_queue_stopped)))

    private fun publish(state: ExportState) {
        ExportStatus.publish(state)
        if (state is ExportState.Running && ExportStatus.busy) wakeLock.hold()
        notifier.update(state)
    }

    private fun cancelByUser(all: Boolean) {
        if (stoppingByCommand) return
        stoppingByCommand = true
        scope.launch {
            run?.cancelAndJoin()
            val cancelled = withContext(Dispatchers.IO) { cancelRunning(all) }
            publish(cancelled.state)
            if (cancelled.continuesQueue) {
                stoppingByCommand = false
                startRun(null)
            } else {
                stopForegroundAndSelf()
            }
        }
    }

    private suspend fun cancelRunning(all: Boolean): CancelOutcome {
        val job = pendingStore.load()
        if (job?.imageDepth != null) {
            val state = ExportState.Paused(getString(R.string.export_image_paused), imageSequence = true)
            rememberImagePause(job, state)
            return CancelOutcome(state, continuesQueue = false)
        }
        val queueId = job?.queueJobId
        discardPending()
        runCatching {
            val queue = ExportQueue(this)
            when {
                all -> queue.remove(null, includeRunning = true)
                queueId != null -> queue.remove(queueId, includeRunning = true)
                else -> Unit
            }
        }.onFailure { Log.w(TAG, "Could not remove the cancelled export from the queue", it) }
        return CancelOutcome(ExportState.Idle, continuesQueue = !all && queueId != null)
    }

    private fun rememberImagePause(job: PendingExport, state: ExportState.Paused) {
        runCatching { pendingStore.save(job.copy(imageHold = state.reason, imageHeld = state.held)) }
            .onFailure { Log.w(TAG, "Could not persist the PNG export pause reason", it) }
    }

    private fun discardImageJob() {
        if (run?.isActive == true || stoppingByCommand) return
        stoppingByCommand = true
        scope.launch {
            val outcome = try {
                val pending = withContext(Dispatchers.IO) { pendingStore.load() }
                if (pending?.imageDepth != null) {
                    ImageSequenceExport(this@ExportService, pending).discard()
                    withContext(Dispatchers.IO) {
                        check(pendingStore.clear()) { getString(R.string.export_image_discard_failed) }
                        deleteWorkspaceOf(this@ExportService, pending)
                    }
                }
                ExportState.Idle
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: Exception) {
                ExportState.Paused(getString(R.string.export_image_paused), held = true, imageSequence = true)
            }
            publish(outcome)
            stopForegroundAndSelf()
        }
    }

    private suspend fun discardPending() {
        val job = pendingStore.load()
        val plan = cancelPlanOf(hasJob = job != null, unpublishedOutput = job?.mediaUri != null)
        job?.let { FolderTempDocuments(this).removeForJob(it.jobId) }
        if (job != null && plan.discardsOutput) {
            discardUnpublishedOutput(job)
            discardUnverifiedDocument(job)
        }
        if (job != null && plan.deletesWorkspace) deleteWorkspaceOf(this, job)
        pendingStore.clear()
    }

    private fun discardUnpublishedOutput(job: PendingExport) {
        runCatching {
            GalleryPublisher(this).discardPending(job.mediaUri?.let(Uri::parse))
        }.onFailure { Log.w(TAG, "Could not remove the unpublished output", it) }
    }

    private suspend fun discardUnverifiedDocument(job: PendingExport) {
        val destination = job.destination?.takeIf { it == job.mediaUri }?.let(Uri::parse) ?: return
        if (DocumentsContract.isTreeUri(destination)) return
        val workspace = ExportWorkspace(workspaceRoot(this), job.workspaceKey ?: return)
        val staged = if (job.audioOnly) workspace.audio else workspace.assembled
        runCatching { DestinationCopier(this).discardUnverified(staged, destination) }
            .onFailure { Log.w(TAG, "Could not remove the unverified document", it) }
    }

    private fun promoteToForeground() {
        val notification = notifier.preparing()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.VANILLA_ICE_CREAM) {
            startForeground(NOTIFICATION_ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROCESSING)
        } else {
            startForeground(NOTIFICATION_ID, notification)
        }
    }

    private fun stopForegroundAndSelf(keepNotification: Boolean = false) {
        stopForeground(if (keepNotification) STOP_FOREGROUND_DETACH else STOP_FOREGROUND_REMOVE)
        if (!keepNotification) notifier.clear()
        stopSelf()
    }

    private class CancelOutcome(val state: ExportState, val continuesQueue: Boolean)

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
            hdrOverride: String? = null,
        ) {
            destination?.let { keepWriteAccess(context, it) }
            val job = try {
                ExportJobFactory(workspaceRoot(context)).create(
                    projectDir = projectDir,
                    sequenceId = sequenceId,
                    preset = preset,
                    destination = destination?.toString(),
                    audioOnly = audioOnly,
                    videoBitrate = videoBitrate,
                    range = range,
                    busy = ExportStatus.busy || PendingExportStore(context).load() != null,
                    hdrOverride = hdrOverride,
                )
            } catch (refused: ExportRefused) {
                ExportStatus.publish(ExportState.Failed(context.getString(refusalMessage(refused.refusal))))
                return
            } catch (failure: IOException) {
                Log.w(TAG, "Could not snapshot the project for export", failure)
                ExportStatus.publish(ExportState.Failed(context.getString(R.string.export_snapshot_failed)))
                return
            }
            PendingExportStore(context).save(job)
            (context.applicationContext as FramewellApp).diagnostics.exportStarted(job.jobId, sequenceId)
            startInForeground(context)
        }

        internal fun enqueue(context: Context, projectDir: File, request: QueueRequest): Int {
            val added = ExportQueue(context).enqueue(projectDir, request)
            if (added > 0) startQueue(context)
            return added
        }

        fun startQueue(context: Context) {
            if (!ExportStatus.busy && PendingExportStore(context).load() == null) startInForeground(context)
        }

        fun retryQueued(context: Context, id: String) {
            ExportQueue(context).retry(id)
            startQueue(context)
        }

        internal fun removeQueued(context: Context, job: QueuedExport) {
            if (job.status == QueueStatus.Running) cancel(context) else ExportQueue(context).remove(job.id)
        }

        fun cancelAll(context: Context) {
            context.startService(Intent(context, ExportService::class.java).setAction(ACTION_CANCEL_ALL))
        }

        fun refreshQueue(context: Context) {
            ExportQueue(context).refresh()
        }

        internal suspend fun startImages(
            context: Context,
            projectDir: File,
            sequenceId: String,
            destination: Uri,
            depth: ImageDepth,
            range: ExportRange?,
        ) {
            check(!ExportStatus.busy) { context.getString(R.string.export_busy_detail) }
            ExportStatus.busy = true
            try {
                withContext(NonCancellable) {
                    val job = withContext(Dispatchers.IO) {
                        createImageJob(context, projectDir, sequenceId, destination, depth, range).also {
                            PendingExportStore(context).save(it)
                        }
                    }
                    (context.applicationContext as FramewellApp).diagnostics.exportStarted(job.jobId, sequenceId)
                    startInForeground(context, imageSequence = true)
                }
            } finally {
                ExportStatus.busy = false
            }
        }

        internal fun discardImages(context: Context) {
            context.startService(Intent(context, ExportService::class.java).setAction(ACTION_DISCARD_IMAGE))
        }

        private fun keepWriteAccess(context: Context, destination: Uri) {
            val flags = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
            runCatching { context.contentResolver.takePersistableUriPermission(destination, flags) }
                .onFailure { Log.w(TAG, "Destination access will not survive a restart", it) }
        }

        fun cancel(context: Context) {
            context.startService(cancelIntent(context))
        }

        fun resumeAfterLaunch(context: Context, crashed: Boolean) {
            if (!ExportStatus.busy) {
                runCatching { ExportQueue(context).recover() }
                    .onFailure { Log.w(TAG, "Could not recover the export queue", it) }
            }
            val job = PendingExportStore(context).load()
            job?.imageHold?.let {
                if (!ExportStatus.busy) ExportStatus.publish(ExportState.Paused(it, held = job.imageHeld, imageSequence = true))
                return
            }
            job?.failure?.let {
                if (!ExportStatus.busy) ExportStatus.publish(ExportState.Paused(it.title, it))
                return
            }
            val step = launchStepOf(
                crashed = crashed,
                busy = ExportStatus.busy,
                hasPending = job != null,
            )
            when (step) {
                LaunchStep.Resume -> startInForeground(context, imageSequence = job?.imageDepth != null)
                LaunchStep.PauseAfterCrash ->
                    ExportStatus.publish(ExportState.Paused(context.getString(R.string.export_paused_after_crash), imageSequence = job?.imageDepth != null))
                LaunchStep.Ignore -> Unit
            }
        }

        fun resumePending(context: Context) {
            if ((state.value as? ExportState.Paused)?.imageSequence == true) retry(context)
            else resumeAfterLaunch(context, crashed = false)
        }

        fun retry(context: Context, software: Boolean = false) {
            startInForeground(
                context,
                retryIntent(context, software),
                imageSequence = (state.value as? ExportState.Paused)?.imageSequence == true,
            )
        }

        internal fun retryIntent(context: Context, software: Boolean): Intent =
            Intent(context, ExportService::class.java).setAction(if (software) ACTION_SOFTWARE else ACTION_RETRY)

        internal fun cancelIntent(context: Context): Intent =
            Intent(context, ExportService::class.java).setAction(ACTION_CANCEL)

        private fun startInForeground(
            context: Context,
            intent: Intent = Intent(context, ExportService::class.java),
            imageSequence: Boolean = false,
        ) {
            try {
                context.startForegroundService(intent)
            } catch (refused: ForegroundServiceStartNotAllowedException) {
                ExportStatus.publish(
                    ExportState.Paused(context.getString(R.string.export_start_later), imageSequence = imageSequence),
                )
            }
        }

        private fun refusalMessage(refusal: AdmissionRefusal): Int = when (refusal) {
            AdmissionRefusal.Busy -> R.string.export_busy_detail
            AdmissionRefusal.RangeInvalid, AdmissionRefusal.SnapshotMissing -> R.string.export_snapshot_missing
        }

        private const val TAG = "ExportService"
        private const val ACTION_RETRY = "app.framewell.export.RETRY"
        private const val ACTION_SOFTWARE = "app.framewell.export.SOFTWARE"
        private const val ACTION_DISCARD_IMAGE = "app.framewell.export.DISCARD_IMAGE"
        private const val ACTION_CANCEL = "app.framewell.export.CANCEL"
        private const val ACTION_CANCEL_ALL = "app.framewell.export.CANCEL_ALL"
    }
}
