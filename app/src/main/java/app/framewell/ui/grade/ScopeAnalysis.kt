package app.framewell.ui.grade

import android.content.Context
import android.net.Uri
import android.util.Log
import app.framewell.media.ThumbnailCache
import app.framewell.model.MediaKind
import app.framewell.render.scopes.ScopeAnalyzer
import app.framewell.render.visual.GradeAssets
import app.framewell.render.visual.GradeScopePass
import app.framewell.render.visual.GradeSettings
import app.framewell.render.visual.clipVisualPlan
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

internal class ScopeAnalysis(
    private val context: Context,
    private val pass: GradeScopePass,
) {
    private val thumbnails = ThumbnailCache(context)
    private val assets = GradeAssets()

    suspend fun outcomeFor(request: ScopeRequest): ScopeOutcome {
        if (request.playing) return ScopeOutcome.Pending
        return try {
            frameFor(request)?.let { ScopeOutcome.Ready(it) } ?: ScopeOutcome.NoFrame
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            Log.w(TAG, "Scope analysis failed", error)
            ScopeOutcome.Failed
        }
    }

    fun close() = pass.close()

    private suspend fun frameFor(request: ScopeRequest): ScopeFrame? {
        val media = request.media ?: return null
        if (request.look == null && media.kind == MediaKind.video) {
            val hdr = withContext(Dispatchers.IO) {
                ScopeAnalyzer.analyzeHdrSource(context, Uri.parse(media.uri), request.sourceUs)
            }
            if (hdr != null) return withContext(Dispatchers.Default) { hdr.toFrame() }
        }
        val source = thumbnails.thumbnail(media, request.sourceUs) ?: return null
        val measured = request.look?.let { pass.render(source, gradeSettings(it), clipVisualPlan(it.clip, source.width, source.height, true, false, false).input, it.clip.sourceProfile) } ?: source
        return withContext(Dispatchers.Default) { ScopeAnalyzer.analyze(measured).toFrame() }
    }

    private suspend fun gradeSettings(look: GradeLook): GradeSettings = withContext(Dispatchers.IO) {
        GradeSettings.from(
            color = look.color,
            lut = assets.lut(look.lutPath),
            lutKind = look.lutKind,
            lutIntensity = look.lutIntensity,
            curve = assets.curve(look.color.curve),
        )
    }

    private companion object {
        const val TAG = "ScopeAnalysis"
    }
}
