package app.framewell.playback

import android.content.Context
import androidx.media3.exoplayer.source.DefaultMediaSourceFactory
import app.framewell.model.Project
import app.framewell.render.RenderContext
import app.framewell.render.timeline.TrackSelection

internal class FallbackAudioMixer(
    private val appContext: Context,
    private val onFailure: (Throwable) -> Unit,
) {
    private val sourceFactory = DefaultMediaSourceFactory(appContext).setLoadOnlySelectedTracks(true)
    private val players = LinkedHashMap<String, FallbackAudioTrack>()
    private var toleranceUs = MIN_DRIFT_US

    fun load(context: RenderContext, generation: Int, positionUs: Long, volume: Float) {
        val project = context.project
        val tracks = TrackSelection.audibleAudio(project)
        toleranceUs = driftToleranceUs(project)
        retainOnly(tracks.mapTo(HashSet()) { it.id })
        for (track in tracks) {
            val player = players.getOrPut(track.id) { FallbackAudioTrack(appContext, onFailure) }
            val playlist = AudioTrackPlaylist.build(context, track, sourceFactory, generation)
            player.load(playlist, positionUs, generation, volume)
        }
    }

    fun setVolume(volume: Float) = forEachPlayer { it.setVolume(volume) }

    fun setPlaying(playing: Boolean, masterUs: Long) = forEachPlayer { it.setPlaying(playing, masterUs, toleranceUs) }

    fun correctDrift(masterUs: Long) = forEachPlayer { it.correctDrift(masterUs, toleranceUs) }

    fun release() {
        forEachPlayer { it.release() }
        players.clear()
    }

    private fun retainOnly(ids: Set<String>) {
        val stale = players.keys.filter { it !in ids }
        for (id in stale) players.remove(id)?.release()
    }

    private fun forEachPlayer(action: (FallbackAudioTrack) -> Unit) {
        players.values.forEach(action)
    }

    private companion object {
        const val MIN_DRIFT_US = 40_000L
        const val MICROS_PER_SECOND = 1_000_000.0

        fun driftToleranceUs(project: Project): Long =
            maxOf(MIN_DRIFT_US, (MICROS_PER_SECOND / project.frameRate).toLong())
    }
}
