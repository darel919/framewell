package app.framewell.device.recording

import android.media.AudioTrack
import app.framewell.device.audio.PcmOutputTrack

internal class HeadphoneMonitor private constructor(private val track: AudioTrack) {
    fun offer(pcm: ByteArray, length: Int) {
        track.write(pcm, 0, length, AudioTrack.WRITE_NON_BLOCKING)
    }

    fun release() {
        track.stop()
        track.release()
    }

    companion object {
        fun open(): HeadphoneMonitor {
            val track = PcmOutputTrack.create(RecordingFormat.SAMPLE_RATE)
                ?: throw IllegalStateException("Headphone monitoring is unavailable")
            track.play()
            return HeadphoneMonitor(track)
        }
    }
}
