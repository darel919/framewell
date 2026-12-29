package app.framewell.device.recording

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.AudioTimestamp
import android.media.AudioTrack
import android.os.SystemClock
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive

internal val loopbackOutputAttributes = AudioAttributes.Builder()
    .setUsage(AudioAttributes.USAGE_MEDIA)
    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
    .build()

internal data class LoopbackReading(val offsetUs: Long, val inputId: Int, val outputId: Int)

internal class LoopbackCapture(context: Context) {
    private val recorderFactory = AudioRecorderFactory(context)

    suspend fun measure(): LoopbackReading? {
        val recorder = recorderFactory.create()
        try {
            val speaker = speaker()
            try {
                return capture(recorder, speaker)
            } finally {
                speaker.release()
            }
        } finally {
            recorder.release()
        }
    }

    private suspend fun capture(recorder: AudioRecord, speaker: AudioTrack): LoopbackReading? {
        val pcm = ShortArray(LoopbackNative.captureFrames())
        val preroll = LoopbackNative.prerollFrames()
        recorder.startRecording()
        val deadline = SystemClock.elapsedRealtime() + CAPTURE_TIMEOUT_MS
        recorder.fill(pcm, 0, preroll, deadline)
        val input = recorder.routedDevice?.id ?: return null
        val cue = System.nanoTime()
        speaker.play()
        recorder.fill(pcm, preroll, pcm.size, deadline)
        val output = speaker.routedDevice?.id ?: return null
        if (recorder.routedDevice?.id != input) return null
        val stamp = AudioTimestamp()
        if (recorder.getTimestamp(stamp, AudioTimestamp.TIMEBASE_MONOTONIC) != AudioRecord.SUCCESS) return null
        val offset = LoopbackNative.measure(pcm, cue, stamp.nanoTime, stamp.framePosition)
        return if (offset >= 0L) LoopbackReading(offset, input, output) else null
    }

    private suspend fun AudioRecord.fill(pcm: ShortArray, from: Int, until: Int, deadline: Long) {
        var next = from
        while (next < until) {
            currentCoroutineContext().ensureActive()
            check(SystemClock.elapsedRealtime() < deadline) { "Microphone capture timed out" }
            val read = read(pcm, next, until - next, AudioRecord.READ_NON_BLOCKING)
            check(read >= 0) { "Microphone read failed with code $read" }
            if (read == 0) delay(READ_INTERVAL_MS)
            next += read
        }
    }

    private fun speaker(): AudioTrack {
        val signal = LoopbackNative.signal()
        val track = AudioTrack.Builder()
            .setAudioAttributes(loopbackOutputAttributes)
            .setAudioFormat(
                AudioFormat.Builder()
                    .setSampleRate(RecordingFormat.SAMPLE_RATE)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                    .build(),
            )
            .setTransferMode(AudioTrack.MODE_STATIC)
            .setBufferSizeInBytes(signal.size * RecordingFormat.BYTES_PER_SAMPLE)
            .build()
        try {
            check(track.state == AudioTrack.STATE_NO_STATIC_DATA) { "Test tone output is unavailable" }
            check(track.write(signal, 0, signal.size, AudioTrack.WRITE_BLOCKING) == signal.size) {
                "Could not load the test tone"
            }
            return track
        } catch (error: Exception) {
            track.release()
            throw error
        }
    }

    private companion object {
        const val CAPTURE_TIMEOUT_MS = 4_000L
        const val READ_INTERVAL_MS = 4L
    }
}
