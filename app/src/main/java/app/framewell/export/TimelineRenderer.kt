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
    private var capFrameRate: Boolean? = null

    suspend fun renderVideo(span: ChunkSpan, target: File, onProgress: (Float) -> Unit) {
        val options = RenderOptions(
            useProxies = false,
            heightLimit = preset.height,
            startUs = span.startUs,
            endUs = span.endUs,
            includeAudio = false,
        )
        renderTo(options, target, onProgress)
    }

    suspend fun renderAudio(target: File, onProgress: (Float) -> Unit) {
        renderTo(RenderOptions(useProxies = false, heightLimit = null, includeVideo = false), target, onProgress)
    }

    private suspend fun renderTo(options: RenderOptions, target: File, onProgress: (Float) -> Unit) {
        val composition = CompositionFactory(context).build(project, options)
            .withExportSettings(preset, capFrameRate = options.includeVideo && capsFrameRate())
        val part = target.tempSibling()
        withContext(Dispatchers.IO) {
            part.delete()
        }
        transformer.runExport(composition, part, onProgress)
        withContext(Dispatchers.IO) {
            target.publishFrom(part)
        }
    }

    private suspend fun capsFrameRate(): Boolean = capFrameRate
        ?: withContext(Dispatchers.IO) { needsFrameRateCap(context, project, preset.fps) }.also { capFrameRate = it }
}
