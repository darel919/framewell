package app.framewell.export

import android.content.Context
import app.framewell.model.Project
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

internal class RenderStage(
    context: Context,
    project: Project,
    preset: ExportPreset,
    private val workspace: ExportWorkspace,
    private val checkpoints: CheckpointStore,
    private val gate: PressureGate,
    private val progress: ExportProgress,
    private val report: (ExportState) -> Unit,
    private val range: ExportRange,
    private val route: RenderRoute,
    size: OutputSize?,
) {
    private val compatibility = context.getString(app.framewell.R.string.export_compatibility)
    private val transformer by lazy { TimelineRenderer(context, project, preset, buildTransformer(context, preset)) }
    private val native by lazy { NativeExport(context, project, preset, checkNotNull(size)) }

    suspend fun renderVideo(spans: List<ChunkSpan>) {
        val pending = withContext(Dispatchers.IO) { spans.withoutCheckpoints(checkpoints::hasChunk) }
        for (span in spans) {
            if (span in pending) renderChunk(span, spans.size)
            progress.completeUnit()
        }
    }

    suspend fun renderAudio() {
        if (!withContext(Dispatchers.IO) { checkpoints.hasAudio() }) {
            gate.awaitClear(report)
            val update: (Float) -> Unit = { fraction ->
                tick(fraction, "Mixing audio", range.startUs + (range.durationUs * fraction).toLong())
            }
            if (route.nativeAudio) native.render(range, workspace.audio, null, update)
            else transformer.renderAudio(workspace.audio, range, update)
            withContext(Dispatchers.IO) { checkpoints.recordAudio() }
        }
        progress.completeUnit()
    }

    private suspend fun renderChunk(span: ChunkSpan, total: Int) {
        gate.awaitClear(report)
        val update: (Float) -> Unit = { fraction ->
            tick(fraction, "Encoding part ${span.index + 1} of $total", span.playheadAt(fraction))
        }
        val file = workspace.chunk(span.index)
        if (route.video != null) native.render(ExportRange(span.startUs, span.endUs), file, route.video, update)
        else transformer.renderVideo(span, file, update)
        withContext(Dispatchers.IO) { checkpoints.recordChunk(span.index) }
    }

    private fun tick(fraction: Float, note: String, playheadUs: Long) {
        progress.advance(fraction, playheadUs)
        val status = if (route.compatibility == null) note else "$compatibility · $note"
        report(progress.snapshot(status).copy(previewAvailable = route.video == null))
    }
}
