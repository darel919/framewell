package app.framewell.render.visual

import java.nio.ByteBuffer

private const val RGBA_BYTES = 4
private const val OPAQUE = 255

internal class CubeLut(val size: Int, val atlas: ByteBuffer) {
    companion object {
        fun parse(text: String): CubeLut {
            val cube = ColorNative.parseCube(text)
            return CubeLut(cube.size, atlasOf(cube))
        }

        private fun atlasOf(cube: CubeData): ByteBuffer {
            val count = cube.size * cube.size * cube.size
            val atlas = ByteBuffer.allocateDirect(count * RGBA_BYTES)
            for (index in 0 until count) {
                val offset = index * 3
                atlas.put(cube.rgb[offset].toColorByte())
                atlas.put(cube.rgb[offset + 1].toColorByte())
                atlas.put(cube.rgb[offset + 2].toColorByte())
                atlas.put(OPAQUE.toByte())
            }
            atlas.rewind()
            return atlas
        }
    }
}

internal fun Float.toColorByte(): Byte = (coerceIn(0f, 1f) * OPAQUE + 0.5f).toInt().toByte()
