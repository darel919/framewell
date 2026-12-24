package app.framewell.device.audio

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack

internal object PcmOutputTrack {
    fun create(sampleRate: Int): AudioTrack? {
        val minBytes = AudioTrack.getMinBufferSize(sampleRate, CHANNEL, ENCODING)
        if (minBytes <= 0) return null
        val track = build(sampleRate, minBytes) ?: return null
        if (track.state != AudioTrack.STATE_INITIALIZED) {
            track.release()
            return null
        }
        return track
    }

    private fun build(sampleRate: Int, bufferBytes: Int): AudioTrack? = try {
        AudioTrack.Builder()
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build(),
            )
            .setAudioFormat(
                AudioFormat.Builder()
                    .setSampleRate(sampleRate)
                    .setChannelMask(CHANNEL)
                    .setEncoding(ENCODING)
                    .build(),
            )
            .setBufferSizeInBytes(bufferBytes)
            .setTransferMode(AudioTrack.MODE_STREAM)
            .setPerformanceMode(AudioTrack.PERFORMANCE_MODE_LOW_LATENCY)
            .build()
    } catch (error: UnsupportedOperationException) {
        null
    }

    private const val CHANNEL = AudioFormat.CHANNEL_OUT_MONO
    private const val ENCODING = AudioFormat.ENCODING_PCM_16BIT
}
