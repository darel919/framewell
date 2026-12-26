package app.framewell.playback

import androidx.media3.common.Player

internal class PreviewClock(private val audio: NativeAudio, private val engine: () -> PreviewEngine) {
    fun stop() {
        if (audio.active) audio.pause() else engine().player.pause()
    }

    fun seek(timeUs: Long) {
        if (audio.active) audio.seekTo(timeUs) else engine().seekTo(timeUs)
    }

    fun positionUs(): Long = if (audio.active) audio.positionUs() else engine().positionUs()

    fun ended(): Boolean = if (audio.active) audio.ended else engine().player.playbackState == Player.STATE_ENDED
}
