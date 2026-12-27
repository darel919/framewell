package app.framewell.device.recording

internal object LoopbackNative {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun captureFrames(): Int
    external fun prerollFrames(): Int
    external fun signal(): ShortArray
    external fun captureOffset(measuredUs: Long, cueNanos: Long, timestampNanos: Long, timestampFrame: Long): Long
    external fun measure(pcm: ShortArray, cueNanos: Long, timestampNanos: Long, timestampFrame: Long): Long
}
