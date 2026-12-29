package app.framewell.render.generator

internal object GeneratorNative {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun pixels(generatorJson: String, width: Int, height: Int): IntArray
}
