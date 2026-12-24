package app.framewell.device.recording

import android.media.AudioRecord
import android.os.SystemClock
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.ShortBuffer

internal class CaptureLoop(
    private val recorder: AudioRecord,
    private val writer: WavWriter,
    private val monitor: HeadphoneMonitor?,
    private val route: AudioRoute,
    private val monitoringEnabled: () -> Boolean,
    private val onReading: (LevelReading) -> Unit,
) {
    private val bytes = ByteArray(RecordingFormat.CHUNK_BYTES)
    private val samples: ShortBuffer = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer()
    private val meter = LevelMeter()

    fun execute(stopRequested: () -> Boolean) {
        recorder.startRecording()
        while (!stopRequested()) {
            val read = recorder.read(bytes, 0, bytes.size)
            check(read >= 0) { "Microphone read failed with code $read" }
            if (read > 0) process(read)
        }
    }

    private fun process(length: Int) {
        writer.append(bytes, length)
        onReading(meter.observe(samples, length / RecordingFormat.BYTES_PER_SAMPLE, SystemClock.elapsedRealtime()))
        if (monitor != null && monitoringEnabled() && route.headphonesConnected()) {
            monitor.offer(bytes, length)
        }
    }
}
