package app.framewell.render.visual

import app.framewell.model.GradeMask
import app.framewell.model.MaskShape
import org.junit.Assert.assertEquals
import org.junit.Test

private const val TOLERANCE = 1e-5f

class GradeMaskCoverageTest {
    private val square = GradeMask()

    @Test
    fun rectangleCoversItsBoxAndInvertFlipsIt() {
        assertEquals(1f, gradeMaskCoverage(square, 0.5f, 0.5f, 1f), TOLERANCE)
        assertEquals(0f, gradeMaskCoverage(square, 0.05f, 0.5f, 1f), TOLERANCE)
        val inverted = square.copy(invert = true)
        assertEquals(0f, gradeMaskCoverage(inverted, 0.5f, 0.5f, 1f), TOLERANCE)
        assertEquals(1f, gradeMaskCoverage(inverted, 0.05f, 0.5f, 1f), TOLERANCE)
    }

    @Test
    fun centreYCountsDownFromTheTopOfTheFrame() {
        val topHalf = square.copy(centerY = 0.25f)
        assertEquals(1f, gradeMaskCoverage(topHalf, 0.5f, 0.75f, 1f), TOLERANCE)
        assertEquals(0f, gradeMaskCoverage(topHalf, 0.5f, 0.25f, 1f), TOLERANCE)
    }

    @Test
    fun featherHalfCoversTheEdgeAndLeavesTheFarSideOut() {
        val soft = square.copy(feather = 1f)
        assertEquals(0.5f, gradeMaskCoverage(soft, 0.75f, 0.5f, 1f), TOLERANCE)
        assertEquals(1f, gradeMaskCoverage(soft, 0.5f, 0.5f, 1f), TOLERANCE)
        assertEquals(0f, gradeMaskCoverage(soft, 0.95f, 0.5f, 1f), TOLERANCE)
    }

    @Test
    fun ellipseDropsTheCornersThatTheRectangleKeeps() {
        val corner = 0.74f
        val ellipse = square.copy(shape = MaskShape.ellipse)
        assertEquals(1f, gradeMaskCoverage(square, corner, corner, 1f), TOLERANCE)
        assertEquals(0f, gradeMaskCoverage(ellipse, corner, corner, 1f), TOLERANCE)
    }

    @Test
    fun rotationTurnsTheShapeWithTheSourcePixels() {
        val bar = square.copy(width = 0.8f, height = 0.1f)
        assertEquals(0f, gradeMaskCoverage(bar, 0.5f, 0.8f, 1f), TOLERANCE)
        assertEquals(1f, gradeMaskCoverage(bar.copy(rotation = 90f), 0.5f, 0.8f, 1f), TOLERANCE)
    }
}
