package app.framewell.render.generator

import app.framewell.model.Generator
import app.framewell.model.GeneratorPattern
import org.junit.Assert.assertEquals
import org.junit.Test
import kotlin.math.roundToInt

private const val FULL_WIDTH = 1920
private const val FULL_HEIGHT = 1080
private const val TOP_ROW_Y = 315
private const val CHROMA_ROW_Y = 675
private const val RAMP_ROW_Y = 765
private const val PLUGE_ROW_Y = 945

private data class Ycc(val y: Int, val cb: Int, val cr: Int)

private fun ycc(argb: Int): Ycc {
    val red = ((argb shr 16) and 0xFF) / 255.0
    val green = ((argb shr 8) and 0xFF) / 255.0
    val blue = (argb and 0xFF) / 255.0
    val luma = 0.2126 * red + 0.7152 * green + 0.0722 * blue
    return Ycc(
        y = (16 + 219 * luma).roundToInt(),
        cb = (128 + 224 * (blue - luma) / 1.8556).roundToInt(),
        cr = (128 + 224 * (red - luma) / 1.5748).roundToInt(),
    )
}

private fun sample(
    pattern: GeneratorPattern,
    x: Int,
    y: Int,
    width: Int = FULL_WIDTH,
    height: Int = FULL_HEIGHT,
): Int = TestPattern.argbAt(Generator(pattern), x, y, width, height)

class TestPatternTest {
    @Test
    fun colorBars75TopRowMatchesRp219LumaAndChromaAtBarCentres() {
        val centres = listOf(100, 342, 548, 754, 959, 1165, 1371, 1577, 1820)
        val expected = listOf(
            Ycc(104, 128, 128),
            Ycc(180, 128, 128),
            Ycc(168, 44, 136),
            Ycc(145, 147, 44),
            Ycc(133, 63, 52),
            Ycc(63, 193, 204),
            Ycc(51, 109, 212),
            Ycc(28, 212, 120),
            Ycc(104, 128, 128),
        )
        centres.zip(expected).forEach { (x, want) ->
            assertEquals(want, ycc(sample(GeneratorPattern.colorBars75, x, TOP_ROW_Y)))
        }
    }

    @Test
    fun colorBarCodesAreFullRangeRgbAtTheReferenceLevels() {
        assertEquals(0xFFBFBFBF.toInt(), sample(GeneratorPattern.colorBars75, 342, TOP_ROW_Y))
        assertEquals(0xFFBFBF00.toInt(), sample(GeneratorPattern.colorBars75, 548, TOP_ROW_Y))
        assertEquals(0xFF666666.toInt(), sample(GeneratorPattern.colorBars75, 100, TOP_ROW_Y))
        assertEquals(0xFFFFFF00.toInt(), sample(GeneratorPattern.colorBars100, 548, TOP_ROW_Y))
        assertEquals(0xFFFFFFFF.toInt(), sample(GeneratorPattern.colorBars100, 960, CHROMA_ROW_Y))
    }

    @Test
    fun chromaReferenceRowUsesFullSaturationSidesAndACentreWhiteAtTheBarLevel() {
        assertEquals(Ycc(188, 154, 16), ycc(sample(GeneratorPattern.colorBars75, 100, CHROMA_ROW_Y)))
        assertEquals(Ycc(180, 128, 128), ycc(sample(GeneratorPattern.colorBars75, 960, CHROMA_ROW_Y)))
        assertEquals(Ycc(32, 240, 118), ycc(sample(GeneratorPattern.colorBars75, 1800, CHROMA_ROW_Y)))
        assertEquals(Ycc(235, 128, 128), ycc(sample(GeneratorPattern.colorBars100, 960, CHROMA_ROW_Y)))
    }

    @Test
    fun rampRowRunsFromZeroToFullBetweenYellowAndRedSides() {
        assertEquals(Ycc(219, 16, 138), ycc(sample(GeneratorPattern.colorBars75, 100, RAMP_ROW_Y)))
        assertEquals(0xFF000000.toInt(), sample(GeneratorPattern.colorBars75, 240, RAMP_ROW_Y))
        assertEquals(0xFF808080.toInt(), sample(GeneratorPattern.colorBars75, 960, RAMP_ROW_Y))
        assertEquals(0xFFFFFFFF.toInt(), sample(GeneratorPattern.colorBars75, 1679, RAMP_ROW_Y))
        assertEquals(Ycc(63, 102, 240), ycc(sample(GeneratorPattern.colorBars75, 1820, RAMP_ROW_Y)))
    }

    @Test
    fun plugeRowSamplesMatchRp219CodesForBlackAndNearBlackSteps() {
        assertEquals(Ycc(49, 128, 128), ycc(sample(GeneratorPattern.colorBars75, 100, PLUGE_ROW_Y)))
        assertEquals(Ycc(16, 128, 128), ycc(sample(GeneratorPattern.colorBars75, 400, PLUGE_ROW_Y)))
        assertEquals(Ycc(235, 128, 128), ycc(sample(GeneratorPattern.colorBars75, 700, PLUGE_ROW_Y)))
        assertEquals(Ycc(20, 128, 128), ycc(sample(GeneratorPattern.colorBars75, 1300, PLUGE_ROW_Y)))
        assertEquals(Ycc(25, 128, 128), ycc(sample(GeneratorPattern.colorBars75, 1440, PLUGE_ROW_Y)))
    }

    @Test
    fun plugeGeneratorUsesTheSameStripAtEveryHeight() {
        assertEquals(0xFF050505.toInt(), sample(GeneratorPattern.pluge, 1300, 100))
        assertEquals(sample(GeneratorPattern.pluge, 1300, 100), sample(GeneratorPattern.pluge, 1300, 1000))
    }

    @Test
    fun grayRampCoversZeroToFullAcrossAnyWidth() {
        assertEquals(0xFF000000.toInt(), sample(GeneratorPattern.grayRamp, 0, 0, width = 1000))
        assertEquals(0xFF808080.toInt(), sample(GeneratorPattern.grayRamp, 500, 0, width = 1000))
        assertEquals(0xFFFFFFFF.toInt(), sample(GeneratorPattern.grayRamp, 999, 0, width = 1000))
    }

    @Test
    fun portraitRasterKeepsTheSameFractionalLayout() {
        assertEquals(0xFFBFBFBF.toInt(), sample(GeneratorPattern.colorBars75, 192, 500, width = 1080, height = 1920))
        assertEquals(0xFF666666.toInt(), sample(GeneratorPattern.colorBars75, 0, 500, width = 1080, height = 1920))
        assertEquals(0xFF262626.toInt(), sample(GeneratorPattern.colorBars75, 0, 1900, width = 1080, height = 1920))
    }

    @Test
    fun solidFillIgnoresAlphaAndKeepsTheColour() {
        val solid = Generator(GeneratorPattern.solid, 0x80FF0000)
        assertEquals(0xFFFF0000.toInt(), TestPattern.argbAt(solid, 0, 0, 16, 16))
    }
}
