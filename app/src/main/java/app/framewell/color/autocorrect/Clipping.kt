package app.framewell.color.autocorrect

internal object Clipping {
    private const val CLIP_LEVEL = 250

    fun fraction(frames: List<IntArray>): Float {
        val total = frames.sumOf { it.size }
        if (total == 0) return 0f
        val clipped = frames.sumOf { frame -> frame.count(::isClipped) }
        return clipped.toFloat() / total
    }

    private fun isClipped(pixel: Int): Boolean =
        maxOf(Argb.red(pixel), Argb.green(pixel), Argb.blue(pixel)) >= CLIP_LEVEL
}
