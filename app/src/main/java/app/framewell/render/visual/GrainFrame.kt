package app.framewell.render.visual

internal object GrainFrame {
    private const val LAYERS = 3
    const val FIELDS_PER_LAYER = 3
    private val GAMMA = 0x9E37_79B9_7F4A_7C15uL.toLong()
    private val MIX_ONE = 0xBF58_476D_1CE4_E5B9uL.toLong()
    private val MIX_TWO = 0x94D0_49BB_1331_11EBuL.toLong()
    private const val UNIT_SHIFT = 40
    private const val UNIT_SCALE = 1 shl 24

    fun layers(presentationTimeUs: Long): FloatArray {
        val values = FloatArray(LAYERS * FIELDS_PER_LAYER)
        for (index in values.indices) {
            val draw = mix(presentationTimeUs + (index + 1) * GAMMA)
            values[index] = when (index % FIELDS_PER_LAYER) {
                0, 1 -> unit(draw) * GrainAtlas.TILE
                else -> (draw and 1L).toFloat()
            }
        }
        return values
    }

    private fun mix(seed: Long): Long {
        var z = seed
        z = (z xor (z ushr 30)) * MIX_ONE
        z = (z xor (z ushr 27)) * MIX_TWO
        return z xor (z ushr 31)
    }

    private fun unit(draw: Long): Float = (draw ushr UNIT_SHIFT).toFloat() / UNIT_SCALE
}
