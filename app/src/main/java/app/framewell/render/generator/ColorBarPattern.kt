package app.framewell.render.generator

import app.framewell.render.generator.ReferenceRaster.PICTURE
import app.framewell.render.generator.ReferenceRaster.SIDE_PANEL

private const val TOP_ROW_END = ReferenceRaster.HEIGHT * 7 / 12
private const val CHROMA_ROW_END = ReferenceRaster.HEIGHT * 8 / 12
private const val RAMP_ROW_END = ReferenceRaster.HEIGHT * 9 / 12
private const val PICTURE_END = SIDE_PANEL + PICTURE

internal class ColorBarPattern(levelPercent: Int) {
    private val level = SignalCodes.percentCode(levelPercent)
    private val sideGray = SignalCodes.grayPercent(40)
    private val white = SignalCodes.gray(level)
    private val fullCyan = SignalCodes.scaled(SignalCodes.FULL_CODE, 0, 1, 1)
    private val fullBlue = SignalCodes.scaled(SignalCodes.FULL_CODE, 0, 0, 1)
    private val fullYellow = SignalCodes.scaled(SignalCodes.FULL_CODE, 1, 1, 0)
    private val fullRed = SignalCodes.scaled(SignalCodes.FULL_CODE, 1, 0, 0)
    private val topRow = Strip(
        widths = intArrayOf(SIDE_PANEL, 205, 206, 206, 205, 206, 206, 206, SIDE_PANEL),
        colors = intArrayOf(
            sideGray,
            primary(1, 1, 1),
            primary(1, 1, 0),
            primary(0, 1, 1),
            primary(0, 1, 0),
            primary(1, 0, 1),
            primary(1, 0, 0),
            primary(0, 0, 1),
            sideGray,
        ),
    )

    fun argbAt(referenceX: Int, referenceY: Int): Int = when {
        referenceY < TOP_ROW_END -> topRow.colorAt(referenceX)
        referenceY < CHROMA_ROW_END -> chromaRowAt(referenceX)
        referenceY < RAMP_ROW_END -> rampRowAt(referenceX)
        else -> PlugePattern.argbAt(referenceX)
    }

    private fun chromaRowAt(referenceX: Int): Int = when {
        referenceX < SIDE_PANEL -> fullCyan
        referenceX >= PICTURE_END -> fullBlue
        else -> white
    }

    private fun rampRowAt(referenceX: Int): Int = when {
        referenceX < SIDE_PANEL -> fullYellow
        referenceX >= PICTURE_END -> fullRed
        else -> SignalCodes.gray(SignalCodes.ramp(referenceX, SIDE_PANEL, PICTURE_END))
    }

    private fun primary(red: Int, green: Int, blue: Int): Int = SignalCodes.scaled(level, red, green, blue)
}
