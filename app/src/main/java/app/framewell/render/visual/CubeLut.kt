package app.framewell.render.visual

import java.nio.ByteBuffer

internal class CubeLut(val texels: Texels) {
    val size: Int get() = texels.width
    val atlas: ByteBuffer get() = texels.rgba8

    companion object {
        fun parse(text: String): CubeLut = CubeLut(ColorNative.cubeTexels(text))
    }
}
