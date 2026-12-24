package app.framewell.render.generator

import app.framewell.model.Generator
import app.framewell.model.GeneratorPattern
import kotlin.math.roundToInt

internal object TestPattern {
    private const val FULL_CODE = 255
    private const val CHANNEL_MASK = 0x00FF_FFFF
    private val opaque = 0xFF shl 24
    private val level75 = codeOf(0.75)
    private val level100 = codeOf(1.0)
    private val plugeCodes = intArrayOf(0, codeOf(0.02), 0, codeOf(0.04))
    private val barFlags = listOf(
        Triple(1, 1, 1),
        Triple(1, 1, 0),
        Triple(0, 1, 1),
        Triple(0, 1, 0),
        Triple(1, 0, 1),
        Triple(1, 0, 0),
        Triple(0, 0, 1),
    )

    fun row(generator: Generator, width: Int): IntArray = IntArray(width) { x -> argbAt(generator, x, width) }

    fun argbAt(generator: Generator, x: Int, width: Int): Int = when (generator.pattern) {
        GeneratorPattern.colorBars75 -> colorBar(x, width, level75)
        GeneratorPattern.colorBars100 -> colorBar(x, width, level100)
        GeneratorPattern.grayRamp -> grayRamp(x, width)
        GeneratorPattern.pluge -> pluge(x, width)
        GeneratorPattern.solid -> opaque or (generator.colorArgb.toInt() and CHANNEL_MASK)
    }

    private fun codeOf(fraction: Double): Int = (FULL_CODE * fraction).roundToInt()

    private fun colorBar(x: Int, width: Int, level: Int): Int {
        val (red, green, blue) = barFlags[x * barFlags.size / width]
        return pack(red * level, green * level, blue * level)
    }

    private fun grayRamp(x: Int, width: Int): Int {
        if (width <= 1) return pack(0, 0, 0)
        val code = (FULL_CODE * x.toDouble() / (width - 1)).roundToInt()
        return pack(code, code, code)
    }

    private fun pluge(x: Int, width: Int): Int {
        val code = plugeCodes[x * plugeCodes.size / width]
        return pack(code, code, code)
    }

    private fun pack(red: Int, green: Int, blue: Int): Int = opaque or (red shl 16) or (green shl 8) or blue
}
