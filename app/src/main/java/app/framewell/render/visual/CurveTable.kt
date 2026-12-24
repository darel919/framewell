package app.framewell.render.visual

import java.nio.ByteBuffer

internal class CurveTable(val rgba: ByteBuffer) {
    companion object {
        const val WIDTH = 256
        private const val OPAQUE = 255
        private const val COLOR_CHANNELS = 3

        fun from(points: List<List<Float>>): CurveTable? {
            if (points.size < 2) return null
            return CurveTable(pack(ColorNative.curve(points)))
        }

        private fun pack(table: FloatArray): ByteBuffer {
            val buffer = ByteBuffer.allocateDirect(WIDTH * 4)
            for (index in 0 until WIDTH) {
                val value = table[index].toColorByte()
                repeat(COLOR_CHANNELS) { buffer.put(value) }
                buffer.put(OPAQUE.toByte())
            }
            buffer.rewind()
            return buffer
        }
    }
}
