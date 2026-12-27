package app.framewell.export

import android.content.Context
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.render.visual.Media3Ledger
import java.io.File
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.put
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

internal class RenderStage(
    private val context: Context,
    private val project: Project,
    private val preset: ExportPreset,
    private val workspace: ExportWorkspace,
    private val checkpoints: CheckpointStore,
    private val gate: PressureGate,
    private val progress: ExportProgress,
    private val report: (ExportState) -> Unit,
    private val range: ExportRange,
    private val route: RenderRoute,
    private val size: OutputSize?,
) {
    private var zeroCopyFellBack = false
    private val delivery = route.target?.let(::DeliveryTarget)
    private val transformer by lazy {
        TimelineRenderer(context, project, preset, buildTransformer(context, preset, delivery), delivery)
    }
    private val native by lazy { NativeExport(context, project, preset, checkNotNull(size), delivery, range.startUs) }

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
            if (route.nativeAudio) native.render(range, workspace.audio, null, null, update)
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
        val chunkRange = ExportRange(span.startUs, span.endUs)
        val nativeRoute = route.video != null
        val offset = if (nativeRoute) chunkRange.startUs - range.startUs else 0L
        val frames = expectedFrames(chunkRange.durationUs, preset.frameRate, offset)
        val expectation = OutputExpectation(
            preset.frameRate, chunkRange.durationUs, frames,
            false, size, delivery?.wire, false, chunkRange, route.description, span.index,
            renderDecision = route.renderDecision,
        )
        val reportFile = workspace.chunkEvidence(span.index)
        val encoder = try {
            if (nativeRoute) renderNativeChunk(chunkRange, file, update)
            else renderTransformerChunk(span, file, update)
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            withContext(Dispatchers.IO) { OutputCheck.recordFailure(reportFile, expectation, failure) }
            throw failure
        }
        withContext(Dispatchers.IO) {
            val refusals = if (nativeRoute) JsonArray(emptyList()) else effectRefusals(checkpoints.ledger(), chunkRange)
            OutputCheck.requireValid(context, file, expectation, reportFile, encoder, refusals)
            checkpoints.recordChunk(span.index)
        }
    }

    private suspend fun renderNativeChunk(range: ExportRange, file: File, update: (Float) -> Unit): JsonObject {
        val ledger = withContext(Dispatchers.IO) { checkpoints.ledger() }
        val outcome = native.render(range, file, route.video, ledger, update)
        withContext(Dispatchers.IO) { checkpoints.saveLedger(outcome.ledger) }
        outcome.held?.let { throw OutputRejected(it) }
        if (outcome.zeroCopyFallback) zeroCopyFellBack = true
        return outcome.evidence
    }

    private suspend fun renderTransformerChunk(span: ChunkSpan, file: File, update: (Float) -> Unit): JsonObject {
        val ledger = withContext(Dispatchers.IO) { checkpoints.ledger() }
        Media3Ledger.begin(ledger)
        try {
            return transformer.renderVideo(span, file, update)
        } finally {
            Media3Ledger.end()?.let { saved ->
                withContext(Dispatchers.IO) { checkpoints.saveLedger(saved) }
            }
        }
    }

    private fun effectRefusals(ledger: JsonElement, range: ExportRange): JsonArray = askCore("export", "deliveryFaults") {
        put("ledger", ledger)
        put("range", CoreJson.format.encodeToJsonElement(ExportRange.serializer(), range))
    }.jsonArray

    private fun disclosure(): String? = when {
        zeroCopyFellBack -> context.getString(app.framewell.R.string.renderer_zero_copy_export_fallback)
        route.zeroCopy -> context.getString(app.framewell.R.string.renderer_zero_copy_export)
        route.zeroCopyRequested -> context.getString(app.framewell.R.string.renderer_zero_copy_unavailable)
        route.compatibility != null -> context.getString(app.framewell.R.string.export_compatibility)
        else -> null
    }

    private fun tick(fraction: Float, note: String, playheadUs: Long) {
        progress.advance(fraction, playheadUs)
        val status = disclosure()?.let { "$it · $note" } ?: note
        report(progress.snapshot(status).copy(previewAvailable = route.video == null))
    }
}
