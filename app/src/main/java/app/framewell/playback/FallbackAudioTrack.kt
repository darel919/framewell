package app.framewell.playback

import android.content.Context
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.SeekParameters
import app.framewell.engine.askCore
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal class FallbackAudioTrack(context: Context, private val onFailure: (Throwable) -> Unit) {
    private val exoPlayer = ExoPlayer.Builder(context)
        .setSeekParameters(SeekParameters.EXACT)
        .build()
        .apply {
            trackSelectionParameters = trackSelectionParameters.buildUpon()
                .setTrackTypeDisabled(C.TRACK_TYPE_VIDEO, true)
                .build()
        }
    private var playlist: AudioTrackPlaylist? = null
    private var generation = NO_GENERATION
    private var masterVolume = 1f
    private val listener = object : Player.Listener {
        override fun onMediaItemTransition(mediaItem: MediaItem?, reason: Int) {
            if (mediaItem.belongsTo(generation)) applyCurrentItem()
        }

        override fun onPlayerError(error: PlaybackException) = onFailure(error)
    }

    init {
        exoPlayer.addListener(listener)
    }

    fun load(plan: AudioTrackPlaylist, positionUs: Long, generation: Int, volume: Float) {
        playlist = plan
        this.generation = generation
        masterVolume = volume
        val index = plan.timeline.indexAt(positionUs)
        exoPlayer.setMediaSources(plan.sources, index, plan.timeline.offsetMs(index, positionUs))
        exoPlayer.prepare()
        applyCurrentItem()
    }

    fun setVolume(volume: Float) {
        masterVolume = volume
        applyVolume()
    }

    fun setPlaying(playing: Boolean, masterUs: Long, toleranceUs: Long) {
        if (playing) alignTo(masterUs, toleranceUs)
        exoPlayer.playWhenReady = playing
    }

    fun correctDrift(masterUs: Long, toleranceUs: Long) {
        if (exoPlayer.playbackState == Player.STATE_READY) alignTo(masterUs, toleranceUs)
    }

    fun release() {
        exoPlayer.release()
    }

    private fun alignTo(masterUs: Long, toleranceUs: Long) {
        val plan = playlist ?: return
        if (!needsRealign(positionUs(), masterUs, toleranceUs)) return
        val index = plan.timeline.indexAt(masterUs)
        exoPlayer.seekTo(index, plan.timeline.offsetMs(index, masterUs))
    }

    private fun needsRealign(positionUs: Long, masterUs: Long, toleranceUs: Long): Boolean =
        askCore("playback", "needsRealign") {
            put("positionUs", positionUs)
            put("masterUs", masterUs)
            put("toleranceUs", toleranceUs)
        }.jsonPrimitive.boolean

    private fun positionUs(): Long {
        val plan = playlist ?: return 0L
        return plan.timeline.projectUs(exoPlayer.currentMediaItemIndex, exoPlayer.currentPosition)
    }

    private fun applyCurrentItem() {
        val plan = playlist ?: return
        exoPlayer.playbackParameters = plan.timeline.rateAt(exoPlayer.currentMediaItemIndex)
        applyVolume()
    }

    private fun applyVolume() {
        val plan = playlist ?: return
        exoPlayer.volume = masterVolume * plan.gainAt(exoPlayer.currentMediaItemIndex)
    }

    private companion object {
        const val NO_GENERATION = -1
    }
}
