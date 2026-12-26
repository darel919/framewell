package app.framewell.export

import android.content.Context
import androidx.media3.transformer.Composition
import androidx.media3.transformer.Transformer
import app.framewell.R
import app.framewell.media.publishFrom
import app.framewell.media.tempSibling
import app.framewell.model.Project
import app.framewell.render.CompositionFactory
import app.framewell.render.RenderOptions
import app.framewell.render.timeline.HeldFrameUnavailable
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonObject

internal class TimelineRenderer(
    private val context: Context,
    private val project: Project,
    private val preset: ExportPreset,
    private val transformer: Transformer,
    private val delivery: DeliveryTarget?,
) {
    suspend fun renderVideo(span: ChunkSpan, target: File, onProgress: (Float) -> Unit): JsonObject {
        val options = RenderOptions(
            useProxies = false,
            heightLimit = preset.heightLimit(project),
            startUs = span.startUs,
            endUs = span.endUs,
            includeAudio = false,
            exportFrameRate = preset.frameRate,
        )
        return renderTo(options, target, onProgress)
    }

    suspend fun renderAudio(target: File, range: ExportRange, onProgress: (Float) -> Unit) {
        val options = RenderOptions(
            useProxies = false,
            heightLimit = null,
            startUs = range.startUs,
            endUs = range.endUs,
            includeVideo = false,
        )
        renderTo(options, target, onProgress)
    }

    private suspend fun renderTo(options: RenderOptions, target: File, onProgress: (Float) -> Unit): JsonObject {
        val composition = buildComposition(options).withExportSettings(delivery)
        val part = target.tempSibling()
        withContext(Dispatchers.IO) {
            part.delete()
        }
        val evidence = transformer.runExport(composition, part, onProgress)
        withContext(Dispatchers.IO) {
            target.publishFrom(part)
        }
        return evidence
    }

    private fun buildComposition(options: RenderOptions): Composition = try {
        CompositionFactory(context).build(project, options)
    } catch (unavailable: HeldFrameUnavailable) {
        val reason = if (unavailable.hdr) R.string.export_held_hdr_unavailable else R.string.export_held_frame_missing
        throw OutputRejected(context.getString(reason))
    }
}
