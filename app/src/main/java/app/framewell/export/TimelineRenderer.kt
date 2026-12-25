package app.framewell.export

import android.content.Context
import androidx.media3.transformer.Transformer
import app.framewell.media.publishFrom
import app.framewell.media.tempSibling
import app.framewell.model.Project
import app.framewell.render.CompositionFactory
import app.framewell.render.RenderOptions
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

internal class TimelineRenderer(
    private val context: Context,
    private val project: Project,
    private val preset: ExportPreset,
    private val transformer: Transformer,
) {
    suspend fun renderVideo(span: ChunkSpan, target: File, onProgress: (Float) -> Unit) {
        val options = RenderOptions(
            useProxies = false,
            heightLimit = preset.heightLimit(project),
            startUs = span.startUs,
            endUs = span.endUs,
            includeAudio = false,
            exportFrameRate = preset.frameRate,
        )
        renderTo(options, target, expectedFrames(span.endUs - span.startUs, preset.frameRate), onProgress)
    }

    suspend fun renderAudio(target: File, range: ExportRange, onProgress: (Float) -> Unit) {
        val options = RenderOptions(
            useProxies = false,
            heightLimit = null,
            startUs = range.startUs,
            endUs = range.endUs,
            includeVideo = false,
        )
        renderTo(options, target, null, onProgress)
    }

    private suspend fun renderTo(options: RenderOptions, target: File, frames: Long?, onProgress: (Float) -> Unit) {
        val composition = CompositionFactory(context).build(project, options)
            .withExportSettings(preset)
        val part = target.tempSibling()
        withContext(Dispatchers.IO) {
            part.delete()
        }
        transformer.runExport(composition, part, onProgress)
        withContext(Dispatchers.IO) {
            if (frames != null) requireEveryFrame(part, frames)
            target.publishFrom(part)
        }
    }
}
