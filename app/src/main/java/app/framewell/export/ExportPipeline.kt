package app.framewell.export

import android.content.Context
import android.net.Uri
import android.util.Log
import androidx.media3.transformer.ExportException
import app.framewell.device.Pressure
import app.framewell.engine.ProjectSession
import app.framewell.model.Project
import app.framewell.render.visual.GradeAssets
import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.withContext

private val SOURCE_READ_CODES = setOf(
    ExportException.ERROR_CODE_IO_UNSPECIFIED,
    ExportException.ERROR_CODE_IO_FILE_NOT_FOUND,
    ExportException.ERROR_CODE_IO_NO_PERMISSION,
    ExportException.ERROR_CODE_IO_READ_POSITION_OUT_OF_RANGE,
)

internal class ExportPipeline(
    private val context: Context,
    private val job: PendingExport,
    private val pressure: StateFlow<Pressure>,
    private val wakeLock: WakeLockGuard,
    private val report: (ExportState) -> Unit,
) {
    private val resolver = context.contentResolver
    private var loaded: Project? = null

    suspend fun run(): ExportState = try {
        export()
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (failure: Exception) {
        failureState(failure)
    }

    private suspend fun export(): ExportState {
        if (job.copyStarted) withContext(Dispatchers.IO) { DestinationCopier(resolver).truncate(Uri.parse(job.destination)) }
        val project = loadProject().also { loaded = it }
        val missing = missingOriginals(project)
        if (missing.isNotEmpty()) return waitFor(missing)
        val preset = withContext(Dispatchers.IO) { ExportPresets.available() }.firstOrNull { it.id == job.presetId }
            ?.withVideoBitrate(job.videoBitrate)
            ?: return ExportState.Failed("This device can't encode ${job.presetId}.")
        val audioNeeded = timelineHasAudio(project)
        if (job.audioOnly && !audioNeeded) return ExportState.Failed("The timeline has no audio to export.")
        GradeAssets.preload(GradeAssets.uncached(project))
        val spans = if (job.audioOnly) emptyList() else planChunks(project.durationUs)
        if (!job.audioOnly && spans.isEmpty()) return ExportState.Failed("The timeline is empty.")
        val key = withContext(Dispatchers.IO) { exportKey(project, preset, job.audioOnly) }
        val plan = Plan(project, preset, ExportWorkspace(workspaceRoot(context), key), spans, audioNeeded)
        return render(plan)
    }

    private suspend fun render(plan: Plan): ExportState {
        val progress = ExportProgress(plan.units, plan.project.durationUs)
        val checkpoints = withContext(Dispatchers.IO) { prepareWorkspace(plan.workspace) }
        val gate = PressureGate(pressure, wakeLock, progress)
        val stage = RenderStage(context, plan.project, plan.preset, plan.workspace, checkpoints, gate, progress, report)
        stage.renderVideo(plan.spans)
        if (plan.audioNeeded) stage.renderAudio()
        val finished = if (job.audioOnly) plan.workspace.audio else FinalMuxer.assemble(plan.workspace, plan.spans, plan.audioFile())
        if (!job.audioOnly) withContext(Dispatchers.IO) { requireEveryFrame(finished, plan.frames) }
        progress.completeUnit()
        report(progress.snapshot("Saving to destination"))
        val destination = Uri.parse(job.destination)
        withContext(Dispatchers.IO) {
            persistWorkspace(plan.workspace, copyStarted = true)
            DestinationCopier(resolver).copy(finished, destination)
        }
        withContext(Dispatchers.IO) { plan.workspace.delete() }
        return ExportState.Done(destination)
    }

    private fun ExportPreset.withVideoBitrate(bitrate: Int?): ExportPreset =
        if (bitrate == null) this else copy(videoBitrate = bitrate)

    private fun prepareWorkspace(workspace: ExportWorkspace): CheckpointStore {
        workspace.directory.mkdirs()
        persistWorkspace(workspace)
        return CheckpointStore(workspace)
    }

    private fun persistWorkspace(workspace: ExportWorkspace, copyStarted: Boolean = job.copyStarted) {
        PendingExportStore(context).save(job.copy(workspaceKey = workspace.key, copyStarted = copyStarted, waiting = emptyList()))
    }

    private suspend fun waitFor(missing: List<PendingSource>): ExportState {
        withContext(Dispatchers.IO) { PendingExportStore(context).save(job.copy(waiting = missing)) }
        return ExportState.Blocked(missing.map { source -> source.name })
    }

    private suspend fun failureState(failure: Exception): ExportState {
        if (failure is ExportException && failure.errorCode in SOURCE_READ_CODES) return sourcePaused()
        Log.w("ExportPipeline", "Export failed", failure)
        val reason = generateSequence(failure as Throwable) { it.cause }.last().message
        return ExportState.Failed(reason ?: failure.message ?: "Export failed.")
    }

    private suspend fun sourcePaused(): ExportState {
        val names = loaded?.let { project -> missingOriginals(project) }.orEmpty().map { source -> source.name }
        val cause = if (names.isEmpty()) "A source file could not be read." else "Could not read ${names.joinToString()}."
        return ExportState.Paused("$cause Reconnect it and resume. Checkpoints are kept.")
    }

    private suspend fun loadProject(): Project = withContext(Dispatchers.IO) {
        val directory = File(job.projectDir)
        check(File(directory, "project.json").isFile) { "The project no longer exists." }
        ProjectSession.open(directory, Project().name).use { session -> session.state.value.project }
    }

    private suspend fun missingOriginals(project: Project): List<PendingSource> =
        withContext(Dispatchers.IO) { OriginalsPreflight(resolver).missing(project) }

    private class Plan(
        val project: Project,
        val preset: ExportPreset,
        val workspace: ExportWorkspace,
        val spans: List<ChunkSpan>,
        val audioNeeded: Boolean,
    ) {
        val frames: Long get() = spans.sumOf { expectedFrames(it.endUs - it.startUs, preset.fps) }
        val units: Int get() = spans.size + (if (audioNeeded) 1 else 0) + 1

        fun audioFile(): File? = if (audioNeeded) workspace.audio else null
    }
}
