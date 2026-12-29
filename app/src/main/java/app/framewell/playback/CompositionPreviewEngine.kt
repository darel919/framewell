package app.framewell.playback

import android.content.Context
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.effect.MultipleInputVideoGraph
import androidx.media3.transformer.CompositionPlayer
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.render.CompositionFactory
import app.framewell.render.RenderOptions
import app.framewell.render.RenderWindow
import app.framewell.render.visual.GradeUnavailable
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.put

internal class CompositionPreviewEngine(
    context: Context,
    metrics: PlaybackMetrics,
    onFailure: (PlaybackException) -> Unit,
    private val layered: Boolean,
) : PreviewEngine {
    private val factory = CompositionFactory(context)
    private val compositionPlayer = CompositionPlayer.Builder(context)
        .apply { if (layered) setVideoGraphFactory(MultipleInputVideoGraph.Factory()) }
        .build()
    private var windowStartUs = 0L
    private var windowDurationUs = 0L

    override val player: Player get() = compositionPlayer

    init {
        compositionPlayer.setVideoFrameMetadataListener(metrics.frameListener)
        compositionPlayer.addListener(object : Player.Listener {
            override fun onPlayerError(error: PlaybackException) = onFailure(error)
        })
    }

    override fun supports(project: Project): Boolean = layered == needsLayering(project)

    override fun load(project: Project, options: RenderOptions, positionUs: Long) {
        val composition = factory.build(project, options, previewTail = true)
        val window = RenderWindow.of(project, options)
        windowStartUs = window.startUs
        windowDurationUs = window.durationUs
        compositionPlayer.setComposition(composition, offsetMs(window.startUs, positionUs))
        compositionPlayer.prepare()
    }

    override fun positionUs(): Long = askCore("playback", "windowPosition") {
        put("windowStartUs", windowStartUs)
        put("windowDurationUs", windowDurationUs)
        put("positionMs", compositionPlayer.currentPosition)
    }.jsonPrimitive.long

    override fun seekTo(positionUs: Long) {
        compositionPlayer.seekTo(offsetMs(windowStartUs, positionUs))
    }

    override fun release() {
        compositionPlayer.release()
        GradeUnavailable.clearMedia3Session()
    }

    private fun offsetMs(originUs: Long, positionUs: Long): Long = askCore("playback", "windowOffsetMs") {
        put("originUs", originUs)
        put("positionUs", positionUs)
    }.jsonPrimitive.long

    companion object {
        fun needsLayering(project: Project): Boolean = askCore("playback", "needsLayering") {
            put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
        }.jsonPrimitive.boolean
    }
}
