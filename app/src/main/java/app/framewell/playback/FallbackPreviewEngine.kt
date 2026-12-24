package app.framewell.playback

import android.content.Context
import androidx.media3.common.C
import androidx.media3.common.Effect
import androidx.media3.common.MediaItem
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.SeekParameters
import app.framewell.model.Project
import app.framewell.render.RenderContext
import app.framewell.render.RenderOptions
import app.framewell.render.timeline.GapImageFiles

internal class FallbackPreviewEngine(
    context: Context,
    metrics: PlaybackMetrics,
    private val onFailure: (Throwable) -> Unit,
) : PreviewEngine {
    private val gapFiles = GapImageFiles(context)
    private val exoPlayer = ExoPlayer.Builder(context).setSeekParameters(SeekParameters.EXACT).build()
    private var playlist: FallbackPlaylist? = null
    private var appliedEffects: List<Effect>? = null

    override val player: Player get() = exoPlayer

    init {
        exoPlayer.setVideoFrameMetadataListener(metrics.frameListener)
        exoPlayer.addAnalyticsListener(metrics.analyticsListener)
        exoPlayer.addListener(object : Player.Listener {
            override fun onMediaItemTransition(mediaItem: MediaItem?, reason: Int) = applyCurrentItem()

            override fun onPlayerError(error: PlaybackException) = onFailure(error)
        })
    }

    override fun load(project: Project, options: RenderOptions, positionUs: Long) {
        val plan = FallbackPlaylist.build(RenderContext.of(project, options, gapFiles))
        playlist = plan
        val index = plan.indexAt(positionUs)
        exoPlayer.setMediaItems(plan.items, index, plan.offsetMs(index, positionUs))
        exoPlayer.prepare()
        applyCurrentItem()
    }

    override fun positionUs(): Long {
        val plan = playlist ?: return 0L
        return plan.projectUs(exoPlayer.currentMediaItemIndex, exoPlayer.currentPosition)
    }

    override fun seekTo(positionUs: Long) {
        val plan = playlist ?: return
        val index = plan.indexAt(positionUs)
        exoPlayer.seekTo(index, plan.offsetMs(index, positionUs))
    }

    override fun release() {
        exoPlayer.release()
    }

    private fun applyCurrentItem() {
        val plan = playlist ?: return
        val index = exoPlayer.currentMediaItemIndex
        exoPlayer.setPlaybackSpeed(plan.speedAt(index))
        setSoundDisabled(plan.isSilentAt(index))
        val effects = plan.effectsAt(index)
        if (effects !== appliedEffects) {
            appliedEffects = effects
            exoPlayer.setVideoEffects(effects)
        }
    }

    private fun setSoundDisabled(disabled: Boolean) {
        val parameters = exoPlayer.trackSelectionParameters
        if (parameters.disabledTrackTypes.contains(C.TRACK_TYPE_AUDIO) == disabled) return
        exoPlayer.trackSelectionParameters =
            parameters.buildUpon().setTrackTypeDisabled(C.TRACK_TYPE_AUDIO, disabled).build()
    }
}
