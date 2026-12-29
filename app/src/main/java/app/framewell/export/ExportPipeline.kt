package app.framewell.export

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import android.util.Log
import androidx.media3.transformer.ExportException
import app.framewell.device.benchmark.RendererProbes
import app.framewell.R
import app.framewell.device.Pressure
import app.framewell.device.installedVersionName
import app.framewell.engine.CoreException
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.SourceMonitor
import app.framewell.model.Project
import app.framewell.playback.rendererFailureOffersSwitch
import app.framewell.render.visual.GradeAssets
import app.framewell.ui.viewer.rendererLabel
import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put

private val SOURCE_READ_CODES = setOf(
    ExportException.ERROR_CODE_IO_UNSPECIFIED,
    ExportException.ERROR_CODE_IO_FILE_NOT_FOUND,
    ExportException.ERROR_CODE_IO_NO_PERMISSION,
    ExportException.ERROR_CODE_IO_READ_POSITION_OUT_OF_RANGE,
)

private class PublishFailure(cause: Exception) : Exception(cause)

private class BlockedByMissing(val names: List<String>) : Exception()

private const val MIME_VIDEO = "video/mp4"
private const val MIME_AUDIO = "audio/mp4"

internal class ExportPipeline(
    private val context: Context,
    private val job: PendingExport,
    private val pressure: StateFlow<Pressure>,
    private val wakeLock: WakeLockGuard,
    private val report: (ExportState) -> Unit,
) {
    private val resolver = context.contentResolver
    private val monitor = SourceMonitor(context)
    private val sourceGate = MissingSourceGate { uris -> monitor.watchUris(uris) }
    private var loaded: Project? = null

    suspend fun run(): ExportState = try {
        export()
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (blocked: BlockedByMissing) {
        ExportState.Blocked(blocked.names)
    } catch (failure: Exception) {
        failureState(failure)
    }

    private suspend fun export(): ExportState {
        val snapshot = verifiedSnapshot()
        val project = originalsOnly(loadProject(snapshot)).also { loaded = it }
        val missing = missingOriginals(project)
        if (missing.isNotEmpty()) {
            if (job.queueJobId != null) return ExportState.Blocked(missing.map { source -> source.name })
            waitFor(missing, project.durationUs)
        }
        val ready = resolvePreset(project) ?: return ExportState.Failed(unavailableMessage())
        val range = rangeOf(project)
        val timeline = timelineFacts(project)
        val raster = if (job.audioOnly) null else ready.outputFor(project)
        if (!job.audioOnly) RendererProbes.await()
        val route = withContext(Dispatchers.IO) { renderRoute(context, project, ready, job, raster, range) }
        if (!route.unavailable) {
            val target = route.target?.let(::DeliveryTarget)
            admissionProblem(
                presetAvailable = true,
                timeline = timeline,
                audioOnly = job.audioOnly,
                range = range,
                target = target,
            )?.let { problem -> return ExportState.Failed(messageOf(problem)) }
        }
        if (route.compatibility != null) GradeAssets.preload(context, GradeAssets.uncached(project))
        val spans = if (job.audioOnly) emptyList() else planChunks(range, ready.frameRate, native = route.video != null)
        val plan = Plan(
            project,
            ready,
            snapshot.workspace,
            range,
            spans,
            timeline.hasAudio,
            raster,
            route,
            job.snapshotSha256,
            installedVersionName(context).takeIf(String::isNotBlank),
        )
        return render(plan)
    }

    private fun messageOf(problem: ExportProblem): String = when (problem) {
        ExportProblem.PresetUnavailable -> unavailableMessage()
        ExportProblem.TimelineEmpty -> context.getString(R.string.delivery_timeline_empty)
        ExportProblem.RangeInvalid -> context.getString(R.string.delivery_range_invalid)
        ExportProblem.NoAudio -> context.getString(R.string.delivery_no_audio)
        ExportProblem.TargetUnresolved -> context.getString(R.string.export_target_unresolved)
    }

    private suspend fun verifiedSnapshot(): ProjectSnapshot = withContext(Dispatchers.IO) {
        val key = checkNotNull(job.workspaceKey) { context.getString(R.string.export_snapshot_missing) }
        val sha256 = checkNotNull(job.snapshotSha256) { context.getString(R.string.export_snapshot_missing) }
        val snapshot = ProjectSnapshot(ExportWorkspace(workspaceRoot(context), key), sha256)
        check(snapshot.isIntact()) { context.getString(R.string.export_snapshot_missing) }
        snapshot
    }

    private suspend fun resolvePreset(project: Project): ExportPreset? = withContext(Dispatchers.IO) {
        val preset = ExportPresets.resolve(job.presetId)?.withVideoBitrate(job.videoBitrate) ?: return@withContext null
        if (job.audioOnly) return@withContext preset
        val output = preset.outputFor(project) ?: return@withContext null
        preset.takeIf { EncoderCatalog.supports(it, output) }
    }

    private fun unavailableMessage(): String {
        val label = ExportPresets.resolve(job.presetId)?.label ?: job.presetId
        return context.getString(R.string.delivery_preset_unavailable, label)
    }

    private fun rangeOf(project: Project): ExportRange = ExportRange(job.startUs, job.endUs ?: project.durationUs)

    private suspend fun render(plan: Plan): ExportState {
        if (plan.route.unavailable) {
            val cause = plan.route.problemCode?.let {
                OutputRejected(
                    OutputCheck.routeHoldMessage(context, it, plan.route.problem, plan.range, plan.route.renderer.toString()),
                    OutputCheck.holdOf(plan.route.problem),
                )
            }
            return pause(plan, R.string.export_renderer_unavailable, cause)
        }
        sweepAbandonedGalleryRows()
        val checkpoints = withContext(Dispatchers.IO) { prepareWorkspace(plan) }
        val progress = try {
            renderSources(plan, checkpoints)
        } catch (failure: Exception) {
            if (failure is CancellationException || failure is BlockedByMissing || job.audioOnly) throw failure
            if (failure is ExportException && failure.errorCode in SOURCE_READ_CODES) throw failure
            return pause(plan, failedStage, failure)
        }
        var qualityWarning: String? = null
        val finished = try {
            assemble(plan).also { qualityWarning = verifyOutput(plan, it, checkpoints) }
        } catch (failure: Exception) {
            if (failure is CancellationException) throw failure
            if (failure !is OutputRejected) withContext(Dispatchers.IO) {
                plan.workspace.manifest.delete()
                OutputCheck.recordFailure(plan.workspace.finalEvidence, plan.expectation())
            }
            return pause(plan, R.string.export_renderer_mux, failure)
        }
        progress.completeUnit()
        val recheck = withContext(Dispatchers.IO) { renderRoute(context, plan.project, plan.preset, job, plan.raster, plan.range) }
        if (recheck.unavailable) {
            return pause(
                plan,
                R.string.export_renderer_unavailable,
                recheck.problemCode?.let {
                    OutputRejected(
                        OutputCheck.routeHoldMessage(context, it, recheck.problem, plan.range, recheck.renderer.toString()),
                        OutputCheck.holdOf(recheck.problem),
                    )
                },
            )
        }
        if (recheck.checkpoint != plan.route.checkpoint) {
            return pause(plan, R.string.export_route_changed, OutputRejected(context.getString(R.string.export_route_changed)))
        }
        report(progress.snapshot(context.getString(R.string.export_saving_destination)))
        val published = try {
            publish(plan, finished)
        } catch (failure: OutputRejected) {
            return pause(plan, R.string.export_renderer_mux, failure)
        } catch (failure: PublishFailure) {
            Log.w("ExportPipeline", "Publish failed for job ${job.jobId}", failure)
            val detail = context.getString(R.string.publish_failed)
            return pause(plan, R.string.export_renderer_mux, OutputRejected(detail))
        }
        return ExportState.Done(published, warning = qualityWarning)
    }

    private var failedStage = R.string.export_renderer_video

    private suspend fun pause(plan: Plan, stage: Int, cause: Exception? = null): ExportState.Paused {
        val renderer = plan.route.renderer
        Log.w("ExportPipeline", "Export paused on $renderer during ${context.getString(stage)}", cause)
        val title = context.getString(R.string.export_renderer_title, context.getString(rendererLabel(renderer)))
        val detail = if (cause is OutputRejected) cause.message.orEmpty() else context.getString(stage)
        val failure = ExportFailure(
            renderer,
            title,
            detail,
            rendererFailureOffersSwitch(renderer),
            headline = (cause as? OutputRejected)?.hold?.let { OutputCheck.heldHeadline(context, it) },
        )
        withContext(Dispatchers.IO) {
            val store = PendingExportStore(context)
            val current = store.load()?.takeIf { it.jobId == job.jobId } ?: job
            store.save(current.copy(failure = failure, retryRenderer = renderer))
        }
        return ExportState.Paused(title, failure, held = cause is OutputRejected)
    }

    private suspend fun assemble(plan: Plan): File {
        if (job.audioOnly) return plan.workspace.audio
        val target = DeliveryTarget(checkNotNull(plan.route.target))
        return if (plan.route.video != null) {
            try {
                assembleNative(plan.workspace, plan.spans, plan.audioFile(), plan.range.startUs, target, plan.route.renderer.toString())
            } catch (failure: CoreException) {
                throw (OutputCheck.assemblyRefusal(context, failure, plan.range, plan.route.description) ?: failure)
            }
        } else {
            FinalMuxer.assemble(plan.workspace, plan.spans, plan.audioFile(), plan.range.startUs, target)
        }
    }

    private suspend fun sweepAbandonedGalleryRows() {
        if (job.destination != null) return
        withContext(Dispatchers.IO) { GalleryPublisher(context).sweepAbandoned(job.mediaUri?.let(Uri::parse)) }
    }

    private suspend fun verifyOutput(plan: Plan, finished: File, checkpoints: CheckpointStore): String? = withContext(Dispatchers.IO) {
        try {
            OutputCheck.requireValid(
                context,
                finished,
                plan.expectation().copy(segments = plan.segmentEvidence()),
                plan.workspace.finalEvidence,
                faults = deliveryRefusals(checkpoints.ledger(), plan.range),
            )
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            plan.workspace.manifest.delete()
            throw failure
        }
    }

    private suspend fun publish(plan: Plan, finished: File): Uri = withContext(Dispatchers.IO) {
        try {
            val folder = job.destination
            if (folder == null) publishToGallery(plan, finished) else publishToFolder(plan, finished, Uri.parse(folder))
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: OutputRejected) {
            throw failure
        } catch (failure: Exception) {
            throw PublishFailure(failure)
        }
    }

    private suspend fun publishToGallery(plan: Plan, finished: File): Uri = GalleryPublisher(context).publish(
        staged = finished,
        displayName = displayNameOf(plan),
        previous = job.mediaUri?.let(Uri::parse),
        audioOnly = job.audioOnly,
        recordRow = { row -> persistJob(copyStarted = true, mediaUri = row.toString()) },
    )

    private fun displayNameOf(plan: Plan): String = job.outputName
        ?: galleryFileName(plan.project.name).let { if (job.audioOnly) it.substringBeforeLast('.') + ".m4a" else it }

    private suspend fun publishToFolder(plan: Plan, finished: File, destination: Uri): Uri {
        val prior = job.mediaUri?.let(Uri::parse)
        if (DocumentsContract.isTreeUri(destination)) {
            return FolderPublisher(context, destination, FolderTempDocuments(context)).publish(
                FolderPublish(
                    staged = finished,
                    jobId = job.jobId,
                    displayName = displayNameOf(plan),
                    mimeType = if (job.audioOnly) MIME_AUDIO else MIME_VIDEO,
                    prior = prior,
                    plannedName = job.folderPublishName,
                    recordName = { name ->
                        val store = PendingExportStore(context)
                        val current = store.load()?.takeIf { it.jobId == job.jobId } ?: job
                        store.save(current.copy(folderPublishName = name))
                    },
                    record = { uri -> persistJob(copyStarted = true, mediaUri = uri.toString()) },
                ),
            )
        }
        val owned = prior != null && prior == destination && job.copyStarted
        val copier = DestinationCopier(context)
        if (owned) copier.resumePublished(finished, destination)?.let { return it }
        return copier.publishPending(finished, destination, owned = owned) {
            persistJob(copyStarted = true, mediaUri = it.toString())
        }
    }

    private fun ExportPreset.withVideoBitrate(bitrate: Int?): ExportPreset =
        if (bitrate == null) this else copy(videoBitrate = bitrate)

    private fun prepareWorkspace(plan: Plan): CheckpointStore {
        persistJob()
        val sources = sourceFingerprint(context, plan.project)
        return CheckpointStore(plan.workspace, "$sources|${plan.route.checkpoint}")
    }

    private fun persistJob(copyStarted: Boolean = job.copyStarted, mediaUri: String? = job.mediaUri) {
        val store = PendingExportStore(context)
        val current = store.load()?.takeIf { it.jobId == job.jobId } ?: job
        store.save(current.copy(copyStarted = copyStarted, mediaUri = mediaUri, waiting = emptyList()))
    }

    private suspend fun renderSources(plan: Plan, checkpoints: CheckpointStore): ExportProgress {
        while (true) {
            val progress = ExportProgress(plan.units, plan.project.durationUs)
            val lost = attemptRender(plan, checkpoints, progress) ?: return progress
            if (job.queueJobId != null) throw BlockedByMissing(lost.map { source -> source.name })
            waitFor(lost, plan.project.durationUs)
        }
    }

    private suspend fun attemptRender(plan: Plan, checkpoints: CheckpointStore, progress: ExportProgress): List<PendingSource>? =
        try {
            sourceGate.runUnlessLost(plan.sources) { renderParts(plan, checkpoints, progress) }
        } catch (readFailure: Exception) {
            if (readFailure is CancellationException) throw readFailure
            offlineSourcesOf(plan).ifEmpty { throw readFailure }
        }

    private suspend fun offlineSourcesOf(plan: Plan): List<PendingSource> {
        val offline = monitor.offlineUris(plan.sources.map(PendingSource::uri))
        return plan.sources.filter { source -> source.uri in offline }
    }

    private suspend fun renderParts(plan: Plan, checkpoints: CheckpointStore, progress: ExportProgress) {
        val stage = RenderStage(
            context, plan.project, plan.preset, plan.workspace, checkpoints, pressureGate(progress), progress, report,
            plan.range, plan.route, plan.raster,
        )
        failedStage = R.string.export_renderer_video
        stage.renderVideo(plan.spans)
        failedStage = R.string.export_renderer_audio
        if (plan.audioNeeded) stage.renderAudio()
    }

    private fun pressureGate(progress: ExportProgress): PressureGate = PressureGate(
        pressure = pressure,
        pauseReason = context.getString(R.string.export_pressure_paused),
        onPause = {
            progress.pauseClock()
            wakeLock.release()
        },
        onResume = {
            progress.resumeClock()
            wakeLock.hold()
        },
    )

    private suspend fun waitFor(missing: List<PendingSource>, durationUs: Long) {
        withContext(Dispatchers.IO) { PendingExportStore(context).save(job.copy(waiting = missing)) }
        report(ExportState.Blocked(missing.map { source -> source.name }))
        sourceGate.awaitReturn(missing)
        report(
            ExportState.Running(
                progress = 0f,
                etaSeconds = null,
                note = context.getString(R.string.export_resuming),
                playheadUs = 0L,
                durationUs = durationUs,
            ),
        )
    }

    private suspend fun failureState(failure: Exception): ExportState {
        if (failure is ExportException && failure.errorCode in SOURCE_READ_CODES) return sourcePaused()
        Log.w("ExportPipeline", "Export failed for job ${job.jobId}", failure)
        val message = if (failure is PublishFailure) {
            context.getString(R.string.publish_failed)
        } else {
            context.getString(R.string.export_failed_detail)
        }
        return ExportState.Failed(message)
    }

    private suspend fun sourcePaused(): ExportState {
        val names = loaded?.let { project -> missingOriginals(project) }.orEmpty().map { source -> source.name }
        val reason = if (names.isEmpty()) {
            context.getString(R.string.export_source_unavailable)
        } else {
            context.getString(R.string.export_source_paused, names.joinToString())
        }
        return ExportState.Paused(reason)
    }

    private suspend fun loadProject(snapshot: ProjectSnapshot): Project = withContext(Dispatchers.IO) {
        val sequenceId = job.sequenceId
        val trackId = job.stemTrackId
        val project = if (sequenceId != null && trackId != null) snapshot.loadStem(sequenceId, trackId) else snapshot.load()
        if (sequenceId == null) project else checkNotNull(project.showing(sequenceId)) { "The exported sequence no longer exists." }
    }

    private suspend fun missingOriginals(project: Project): List<PendingSource> =
        withContext(Dispatchers.IO) { OriginalsPreflight.forResolver(resolver).missing(project, rangeOf(project), job.audioOnly) }

    private suspend fun originalsOnly(project: Project): Project = withContext(Dispatchers.IO) {
        val reply = askCore("export", "originalsOnly") { putProject(project) }
        CoreJson.format.decodeFromJsonElement(Project.serializer(), reply)
    }

    private class Plan(
        val project: Project,
        val preset: ExportPreset,
        val workspace: ExportWorkspace,
        val range: ExportRange,
        val spans: List<ChunkSpan>,
        val audioNeeded: Boolean,
        val raster: OutputSize?,
        val route: RenderRoute,
        val snapshotSha256: String?,
        val appVersion: String?,
    ) {
        val sources: List<PendingSource> = sourcesNeededBy(project, range, route.target == null)
        val frames: Long get() = spans.sumOf { span ->
            val offset = if (route.video != null) span.startUs - range.startUs else 0L
            expectedFrames(span.endUs - span.startUs, preset.frameRate, offset)
        }
        val units: Int get() = spans.size + (if (audioNeeded) 1 else 0) + 1

        fun audioFile(): File? = if (audioNeeded) workspace.audio else null

        fun segmentEvidence(): JsonArray = JsonArray(spans.map { span ->
            val json = CoreJson.format.parseToJsonElement(workspace.chunkEvidence(span.index).readText()).jsonObject
            buildJsonObject {
                for (key in listOf("segment", "range", "route", "decision", "encoder", "frameEvidence", "firstFrameEvidence")) {
                    json[key]?.let { put(key, it) }
                }
            }
        })

        fun expectation(): OutputExpectation = OutputExpectation(
            rate = preset.frameRate,
            durationUs = range.durationUs,
            frames = frames,
            hasAudio = audioNeeded,
            raster = raster,
            target = route.target,
            audioOnly = route.target == null,
            range = range,
            route = route.description,
            sequenceId = project.activeSequenceId,
            snapshotSha256 = snapshotSha256,
            appVersion = appVersion,
            policyRevision = route.checkpoint,
            sourceFacts = sourceFactsOf(project),
            renderDecision = route.renderDecision,
        )
    }
}
