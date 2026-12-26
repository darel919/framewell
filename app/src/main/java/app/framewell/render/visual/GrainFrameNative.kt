package app.framewell.render.visual

internal object GrainFrameNative {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun layers(presentationTimeUs: Long, out: FloatArray)
}
