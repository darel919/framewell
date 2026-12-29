package app.framewell.playback

import android.content.Context
import androidx.media3.common.C
import androidx.media3.common.Effect
import androidx.media3.common.MediaItem
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.ScrubbingModeParameters
import androidx.media3.exoplayer.SeekParameters
import app.framewell.model.Project
import app.framewell.render.RenderContext
import app.framewell.render.RenderOptions
import app.framewell.render.timeline.GapImageFiles

private const val DRIFT_CHECK_INTERVAL_MS = 250L

internal class FallbackPreviewEngine(
    context: Context,
    metrics: PlaybackMetrics,
    private val onFailure: (Throwable) -> Unit,
    private val onLayerUnavailable: (List<LayerUnavailableSpan>) -> Unit,
) : PreviewEngine {
    private val gapFiles = GapImageFiles(context)
    private val exoPlayer = ExoPlayer.Builder(context).setSeekParameters(SeekParameters.EXACT).build()
    private val audio = FallbackAudioMixer(context, onFailure)
    private val driftCheck = RepeatingTask(exoPlayer.applicationLooper, DRIFT_CHECK_INTERVAL_MS) {
        audio.correctDrift(positionUs())
    }
    private var generation = 0
    private var playlist: FallbackPlaylist? = null
    private var appliedEffects: List<Effect>? = null

    override val player: Player get() = exoPlayer

    private val listener = object : Player.Listener {
        override fun onMediaItemTransition(mediaItem: MediaItem?, reason: Int) {
            if (mediaItem.belongsTo(generation)) applyCurrentItem()
        }

        override fun onPlayerError(error: PlaybackException) = onFailure(error)

        override fun onVolumeChanged(volume: Float) = audio.setVolume(volume)

        override fun onIsPlayingChanged(isPlaying: Boolean) = onPlayingChanged(isPlaying)
    }

    init {
        exoPlayer.setVideoFrameMetadataListener(metrics.frameListener)
        exoPlayer.addListener(listener)
        exoPlayer.setScrubbingModeParameters(
            ScrubbingModeParameters.Builder()
                .setAllowSkippingKeyFrameReset(false)
                .setAllowSkippingMediaCodecFlush(false)
                .build(),
        )
        exoPlayer.setScrubbingModeEnabled(true)
    }

    override fun load(project: Project, options: RenderOptions, positionUs: Long) {
        val context = RenderContext.of(project, options, gapFiles)
        val nextGeneration = generation + 1
        val plan = FallbackPlaylist.build(context, nextGeneration)
        onLayerUnavailable(plan.layerUnavailableSpans)
        generation = nextGeneration
        playlist = plan
        val index = plan.timeline.indexAt(positionUs)
        exoPlayer.setMediaItems(plan.items, index, plan.timeline.offsetMs(index, positionUs))
        exoPlayer.prepare()
        applyCurrentItem()
        audio.load(context, generation, positionUs, exoPlayer.volume)
        onPlayingChanged(exoPlayer.isPlaying)
    }

    override fun positionUs(): Long {
        val plan = playlist ?: return 0L
        return plan.timeline.projectUs(exoPlayer.currentMediaItemIndex, exoPlayer.currentPosition)
    }

    override fun seekTo(positionUs: Long) {
        val plan = playlist ?: return
        val index = plan.timeline.indexAt(positionUs)
        exoPlayer.seekTo(index, plan.timeline.offsetMs(index, positionUs))
    }

    override fun release() {
        driftCheck.stop()
        audio.release()
        exoPlayer.release()
    }

    private fun onPlayingChanged(playing: Boolean) {
        exoPlayer.setScrubbingModeEnabled(!playing)
        audio.setPlaying(playing, positionUs())
        if (playing) driftCheck.start() else driftCheck.stop()
    }

    private fun applyCurrentItem() {
        val plan = playlist ?: return
        val index = exoPlayer.currentMediaItemIndex
        exoPlayer.playbackParameters = plan.timeline.rateAt(index)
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
