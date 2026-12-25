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
) {
    private val renderer = TimelineRenderer(context, project, preset, buildTransformer(context, preset))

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
            renderer.renderAudio(workspace.audio, range) { fraction ->
                tick(fraction, "Mixing audio", range.startUs + (range.durationUs * fraction).toLong())
            }
            withContext(Dispatchers.IO) { checkpoints.recordAudio() }
        }
        progress.completeUnit()
    }

    private suspend fun renderChunk(span: ChunkSpan, total: Int) {
        gate.awaitClear(report)
        renderer.renderVideo(span, workspace.chunk(span.index)) { fraction ->
            tick(fraction, "Encoding part ${span.index + 1} of $total", span.playheadAt(fraction))
        }
        withContext(Dispatchers.IO) { checkpoints.recordChunk(span.index) }
    }

    private fun tick(fraction: Float, note: String, playheadUs: Long) {
        progress.advance(fraction, playheadUs)
        report(progress.snapshot(note))
    }
}
