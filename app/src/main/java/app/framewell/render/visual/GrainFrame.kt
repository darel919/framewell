package app.framewell.render.visual

internal object GrainFrame {
    private const val LAYERS = 3
    const val FIELDS_PER_LAYER = 3
    private val values = FloatArray(LAYERS * FIELDS_PER_LAYER)

    fun layers(presentationTimeUs: Long): FloatArray {
        GrainFrameNative.layers(presentationTimeUs, values)
        return values
    }
}
