package app.framewell.render.generator

import app.framewell.model.Generator
import app.framewell.model.GeneratorPattern

internal object TestPattern {
    private val bars75 = ColorBarPattern(75)
    private val bars100 = ColorBarPattern(100)

    fun row(generator: Generator, width: Int, height: Int, y: Int): IntArray =
        IntArray(width) { x -> argbAt(generator, x, y, width, height) }

    fun argbAt(generator: Generator, x: Int, y: Int, width: Int, height: Int): Int {
        val referenceX = ReferenceRaster.x(x, width)
        val referenceY = ReferenceRaster.y(y, height)
        return when (generator.pattern) {
            GeneratorPattern.colorBars75 -> bars75.argbAt(referenceX, referenceY)
            GeneratorPattern.colorBars100 -> bars100.argbAt(referenceX, referenceY)
            GeneratorPattern.grayRamp -> SignalCodes.gray(SignalCodes.ramp(x, 0, width))
            GeneratorPattern.pluge -> PlugePattern.argbAt(referenceX)
            GeneratorPattern.solid -> SignalCodes.opaqueRgb(generator.colorArgb.toInt())
        }
    }
}
