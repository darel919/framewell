package app.framewell.render.generator

import app.framewell.render.generator.ReferenceRaster.SIDE_PANEL

internal object PlugePattern {
    private val strip = Strip(
        widths = intArrayOf(SIDE_PANEL, 309, 411, 171, 69, 68, 69, 68, 69, 206, SIDE_PANEL),
        colors = intArrayOf(
            SignalCodes.grayPercent(15),
            SignalCodes.grayPercent(0),
            SignalCodes.grayPercent(100),
            SignalCodes.grayPercent(0),
            SignalCodes.grayPercent(0),
            SignalCodes.grayPercent(0),
            SignalCodes.grayPercent(2),
            SignalCodes.grayPercent(0),
            SignalCodes.grayPercent(4),
            SignalCodes.grayPercent(0),
            SignalCodes.grayPercent(15),
        ),
    )

    fun argbAt(referenceX: Int): Int = strip.colorAt(referenceX)
}
