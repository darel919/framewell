package app.framewell.device.benchmark

import android.media.AudioTimestamp
import android.media.AudioTrack
import app.framewell.device.audio.PcmOutputTrack

internal class AudioTimingProbe(private val sampleRate: Int, private val periodFrames: Int) {
    fun outputLatencyUs(): Long {
        val track = PcmOutputTrack.create(sampleRate)
            ?: throw BenchmarkUnavailableException("No output track for the latency probe")
        try {
            track.play()
            return awaitLatencyUs(track)
        } finally {
            track.stop()
            track.release()
        }
    }

    private fun awaitLatencyUs(track: AudioTrack): Long {
        val silence = ByteArray(periodFrames * BYTES_PER_FRAME)
        val timestamp = AudioTimestamp()
        val deadlineNanos = System.nanoTime() + TIMEOUT_NANOS
        var writtenFrames = 0L
        while (System.nanoTime() < deadlineNanos) {
            val written = track.write(silence, 0, silence.size)
            if (written < 0) throw BenchmarkUnavailableException("Silent write failed with code $written")
            writtenFrames += written / BYTES_PER_FRAME
            if (track.getTimestamp(timestamp) && timestamp.framePosition > 0L) {
                return queuedLatencyUs(timestamp, writtenFrames)
            }
        }
        throw BenchmarkUnavailableException("Output timestamp never became available")
    }

    private fun queuedLatencyUs(timestamp: AudioTimestamp, writtenFrames: Long): Long {
        val elapsedNanos = System.nanoTime() - timestamp.nanoTime
        val playedFrames = timestamp.framePosition + elapsedNanos * sampleRate / NANOS_PER_SECOND
        val queuedFrames = (writtenFrames - playedFrames).coerceAtLeast(0L)
        return queuedFrames * MICROS_PER_SECOND / sampleRate
    }

    private companion object {
        const val BYTES_PER_FRAME = 2
        const val TIMEOUT_NANOS = 1_000_000_000L
        const val NANOS_PER_SECOND = 1_000_000_000L
        const val MICROS_PER_SECOND = 1_000_000L
    }
}
