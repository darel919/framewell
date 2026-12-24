package app.framewell.color.autocorrect

internal object Argb {
    fun red(pixel: Int): Int = (pixel shr 16) and 0xFF

    fun green(pixel: Int): Int = (pixel shr 8) and 0xFF

    fun blue(pixel: Int): Int = pixel and 0xFF
}
