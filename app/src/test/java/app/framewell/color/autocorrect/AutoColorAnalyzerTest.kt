package app.framewell.color.autocorrect

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.pow
import kotlin.math.roundToInt

class AutoColorAnalyzerTest {
    @Test
    fun darkFootageIsBrightenedWithoutColourShift() {
        val corrected = expectCorrection(AutoColorAnalyzer.analyze(listOf(grayRamp(0.04f, 0.22f))))
        val graded = grade(corrected.correction, 0.13f, 0.13f, 0.13f)

        assertTrue("expected brightening, got ${graded[0]}", graded[0] > 0.13f + 0.1f)
        assertTrue("channels diverged: $graded", graded.max() - graded.min() < 0.001f)
        assertTrue(AutoColorWarning.LowLight in corrected.warnings)
    }

    @Test
    fun blueCastIsPulledTowardNeutralOnMidtones() {
        val frame = IntArray(256) { index ->
            val value = 0.2f + 0.4f * index / 255f
            argb(value, value, 1.5f * value)
        }
        val corrected = expectCorrection(AutoColorAnalyzer.analyze(listOf(frame)))
        val graded = grade(corrected.correction, 0.4f, 0.4f, 0.6f)

        assertTrue("blue still differs from red: $graded", abs(graded[2] - graded[0]) < 0.02f)
        assertTrue("green differs from red: $graded", abs(graded[1] - graded[0]) < 0.02f)
    }

    @Test
    fun balancedNeutralFootageStaysNearlyUnchanged() {
        val corrected = expectCorrection(AutoColorAnalyzer.analyze(listOf(grayRamp(0.02f, 0.97f))))

        corrected.correction.lift.forEach { assertNear(0f, it, TOLERANCE) }
        corrected.correction.gain.forEach { assertNear(1f, it, TOLERANCE) }
        corrected.correction.gamma.forEach { assertNear(1f, it, TOLERANCE) }
        assertTrue("unexpected warnings: ${corrected.warnings}", corrected.warnings.isEmpty())
    }

    @Test
    fun allBlackFramesProduceNoCorrection() {
        val outcome = AutoColorAnalyzer.analyze(listOf(IntArray(64) { argb(0f, 0f, 0f) }))

        assertEquals(AutoColorOutcome.NoSignal, outcome)
    }

    private fun expectCorrection(outcome: AutoColorOutcome): AutoColorOutcome.Corrected =
        outcome as? AutoColorOutcome.Corrected ?: throw AssertionError("expected a correction, was $outcome")

    private fun grayRamp(low: Float, high: Float): IntArray = IntArray(256) { index ->
        val value = low + (high - low) * index / 255f
        argb(value, value, value)
    }

    private fun argb(red: Float, green: Float, blue: Float): Int =
        (0xFF shl 24) or (channel(red) shl 16) or (channel(green) shl 8) or channel(blue)

    private fun channel(value: Float): Int = (value * 255f).roundToInt().coerceIn(0, 255)

    private fun grade(correction: ColorCorrection, red: Float, green: Float, blue: Float): List<Float> =
        listOf(red, green, blue).mapIndexed { index, value ->
            val lifted = correction.gain[index] * (value + correction.lift[index] * (1f - value))
            max(lifted, 0f).pow(1f / correction.gamma[index]).coerceIn(0f, 1f)
        }

    private fun assertNear(expected: Float, actual: Float, tolerance: Float) {
        assertTrue("expected $expected within $tolerance but was $actual", abs(expected - actual) <= tolerance)
    }

    private companion object {
        const val TOLERANCE = 0.01f
    }
}
