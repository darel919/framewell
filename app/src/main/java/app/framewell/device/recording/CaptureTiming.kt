package app.framewell.device.recording

import android.media.AudioRecord
import android.media.AudioTimestamp

data class CaptureTiming(
    val inputId: Int?,
    private val timestampNanos: Long,
    private val timestampFrame: Long,
) {
    fun offsetAtCue(measuredUs: Long, cueNanos: Long): Long? =
        LoopbackNative.captureOffset(measuredUs, cueNanos, timestampNanos, timestampFrame)
            .takeUnless { it == Long.MIN_VALUE }

    internal companion object {
        fun from(recorder: AudioRecord, routeChanged: Boolean): CaptureTiming {
            val input = if (routeChanged) null else recorder.routedDevice?.id
            val stamp = AudioTimestamp()
            if (recorder.getTimestamp(stamp, AudioTimestamp.TIMEBASE_MONOTONIC) != AudioRecord.SUCCESS) {
                return CaptureTiming(input, 0L, 0L)
            }
            return CaptureTiming(input, stamp.nanoTime, stamp.framePosition)
        }
    }
}
