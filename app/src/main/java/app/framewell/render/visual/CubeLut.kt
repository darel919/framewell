package app.framewell.render.visual

internal class CubeLut(
    val pages: List<Texels>,
    val size: Int,
    val columns: Int,
    val bankCapacity: Int,
    val domainMin: FloatArray,
    val domainMax: FloatArray,
) {
    val texels: Texels get() = pages.first()
    val byteSize: Int get() = pages.sumOf { it.byteSize }

    companion object {
        fun parse(text: String): CubeLut = ColorNative.cubeLut(text)
    }
}
