package app.framewell.playback

import android.content.Context
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.effect.MultipleInputVideoGraph
import androidx.media3.transformer.CompositionPlayer
import app.framewell.model.Project
import app.framewell.render.CompositionFactory
import app.framewell.render.RenderOptions
import app.framewell.render.RenderWindow
import app.framewell.render.timeline.TrackSelection

private const val MICROS_PER_MILLI = 1_000L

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
        compositionPlayer.addAnalyticsListener(metrics.analyticsListener)
        compositionPlayer.addListener(object : Player.Listener {
            override fun onPlayerError(error: PlaybackException) = onFailure(error)
        })
    }

    override fun supports(project: Project): Boolean = layered == needsLayering(project)

    override fun load(project: Project, options: RenderOptions, positionUs: Long) {
        val composition = factory.build(project, options)
        val window = RenderWindow.of(project, options)
        windowStartUs = window.startUs
        windowDurationUs = window.durationUs
        compositionPlayer.setComposition(composition, offsetMs(window.startUs, positionUs))
        compositionPlayer.prepare()
    }

    override fun positionUs(): Long =
        windowStartUs + (compositionPlayer.currentPosition * MICROS_PER_MILLI).coerceIn(0L, windowDurationUs)

    override fun seekTo(positionUs: Long) {
        compositionPlayer.seekTo(offsetMs(windowStartUs, positionUs))
    }

    override fun release() {
        compositionPlayer.release()
    }

    private fun offsetMs(originUs: Long, positionUs: Long): Long =
        (positionUs - originUs).coerceAtLeast(0L) / MICROS_PER_MILLI

    companion object {
        fun needsLayering(project: Project): Boolean = TrackSelection.pictureTracks(project).size > 1
    }
}
