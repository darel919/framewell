package app.framewell.render.visual

internal class CubeLut(
    val texels: Texels,
    val size: Int,
    val columns: Int,
    val domainMin: FloatArray,
    val domainMax: FloatArray,
) {
    companion object {
        fun parse(text: String): CubeLut = ColorNative.cubeLut(text)
    }
}
