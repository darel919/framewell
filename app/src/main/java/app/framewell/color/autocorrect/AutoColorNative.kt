package app.framewell.color.autocorrect

internal object AutoColorNative {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun analyze(frames: Array<IntArray>): String
}
