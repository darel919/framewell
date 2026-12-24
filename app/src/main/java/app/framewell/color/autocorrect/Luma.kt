package app.framewell.color.autocorrect

internal object Luma {
    private const val RED_WEIGHT = 0.299f
    private const val GREEN_WEIGHT = 0.587f
    private const val BLUE_WEIGHT = 0.114f

    fun of(red: Float, green: Float, blue: Float): Float =
        RED_WEIGHT * red + GREEN_WEIGHT * green + BLUE_WEIGHT * blue
}
