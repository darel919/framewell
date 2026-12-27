package app.framewell.device.recording

import android.media.AudioDeviceInfo
import android.media.AudioRecord
import java.io.File

internal class CaptureSession(
    private val file: File,
    private val recorder: AudioRecord,
    writer: WavWriter,
    monitor: HeadphoneMonitor?,
    route: AudioRoute,
    monitoringEnabled: () -> Boolean,
    private val onReading: (LevelReading) -> Unit,
) {
    private val loop = CaptureLoop(recorder, writer, monitor, route, monitoringEnabled, ::publish)
    private val releaser = Releaser(recorder, writer, monitor)
    private val worker = Thread { capture() }.apply { name = WORKER_NAME }

    @Volatile private var inputId: Int? = null
    @Volatile private var routeChanged = false
    @Volatile private var stopRequested = false
    @Volatile private var failure: Throwable? = null

    fun begin() {
        recorder.startRecording()
        worker.start()
    }

    fun routedDevice(): AudioDeviceInfo? = recorder.routedDevice

    fun timing(): CaptureTiming =
        CaptureTiming.from(recorder, routeChanged || (inputId != null && inputId != recorder.routedDevice?.id))

    fun release() = releaser.release()

    private fun publish(reading: LevelReading) {
        val current = recorder.routedDevice?.id
        if (inputId != null && current != inputId) routeChanged = true
        inputId = current
        onReading(reading)
    }

    fun finish(): File {
        stopRequested = true
        worker.join()
        failure?.let { throw IllegalStateException("Voiceover recording failed", it) }
        return file
    }

    private fun capture() {
        val loopError = runCatching { loop.execute { stopRequested } }.exceptionOrNull()
        val releaseError = runCatching { releaser.release() }.exceptionOrNull()
        loopError?.let { error -> releaseError?.let(error::addSuppressed) }
        failure = loopError ?: releaseError
    }

    private companion object {
        const val WORKER_NAME = "voiceover-capture"
    }
}

private class Releaser(
    private val recorder: AudioRecord,
    private val writer: WavWriter,
    private val monitor: HeadphoneMonitor?,
) {
    fun release() {
        try {
            recorder.stop()
        } finally {
            recorder.release()
            monitor?.release()
            writer.close()
        }
    }
}
