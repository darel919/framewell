package app.framewell.render.generator

internal object ReferenceRaster {
    const val WIDTH = 1920
    const val HEIGHT = 1080
    const val SIDE_PANEL = WIDTH / 8
    const val PICTURE = WIDTH - 2 * SIDE_PANEL

    fun x(pixel: Int, width: Int): Int = pixel * WIDTH / width

    fun y(pixel: Int, height: Int): Int = pixel * HEIGHT / height
}
