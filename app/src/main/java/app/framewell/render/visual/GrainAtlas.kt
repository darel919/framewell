package app.framewell.render.visual

import java.nio.ByteBuffer

internal object GrainAtlas {
    const val TILE = 256
    const val LEVELS = 8
    const val CHANNELS = 3
    const val BAND_ROWS = TILE + 2
    const val ATLAS_ROWS = LEVELS * BAND_ROWS
    private const val RGBA_BYTES = 4
    private const val OPAQUE = 255

    val pixels: ByteBuffer by lazy { pack(GrainNative.tiles()) }

    private fun pack(tiles: GrainTiles): ByteBuffer {
        require(tiles.tile == TILE && tiles.levels == LEVELS && tiles.channels == CHANNELS) {
            "Grain atlas has an unexpected layout"
        }
        val buffer = ByteBuffer.allocateDirect(TILE * ATLAS_ROWS * RGBA_BYTES)
        for (level in 0 until LEVELS) {
            for (row in 0 until BAND_ROWS) {
                val source = (row - 1 + TILE) % TILE
                putRow(buffer, tiles.bytes, (level * TILE + source) * TILE)
            }
        }
        buffer.rewind()
        return buffer
    }

    private fun putRow(buffer: ByteBuffer, bytes: ByteArray, firstTexel: Int) {
        for (column in 0 until TILE) {
            val source = (firstTexel + column) * CHANNELS
            buffer.put(bytes[source]).put(bytes[source + 1]).put(bytes[source + 2]).put(OPAQUE.toByte())
        }
    }
}
