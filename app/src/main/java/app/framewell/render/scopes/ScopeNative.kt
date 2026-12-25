package app.framewell.render.scopes

internal object ScopeNative {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun analyze(argb: IntArray, width: Int, height: Int, out: IntArray)
}
