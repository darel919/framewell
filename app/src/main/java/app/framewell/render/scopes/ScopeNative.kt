package app.framewell.render.scopes

internal object ScopeNative {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun analyzeHdrSource(fd: Int, offset: Long, length: Long, timeUs: Long, out: IntArray): Int

    external fun analyze(argb: IntArray, width: Int, height: Int, out: IntArray)
}
