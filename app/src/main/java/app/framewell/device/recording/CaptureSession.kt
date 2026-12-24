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
    onReading: (LevelReading) -> Unit,
) {
    private val loop = CaptureLoop(recorder, writer, monitor, route, monitoringEnabled, onReading)
    private val releaser = Releaser(recorder, writer, monitor)
    private val worker = Thread { capture() }.apply { name = WORKER_NAME }

    @Volatile private var stopRequested = false
    @Volatile private var failure: Throwable? = null

    fun begin() {
        worker.start()
    }

    fun routedDevice(): AudioDeviceInfo? = recorder.routedDevice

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
