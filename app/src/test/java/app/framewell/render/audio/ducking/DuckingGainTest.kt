package app.framewell.render.audio.ducking

import java.util.concurrent.CompletableFuture
import org.junit.Assert.assertArrayEquals
import org.junit.Test

class DuckingGainTest {
    @Test
    fun gainFollowsTheCurveAndInterpolatesBetweenWindows() {
        val curve = CompletableFuture.completedFuture(floatArrayOf(1f, 0.5f, 0.25f))
        val samples = FloatArray(10) { 1f }
        DuckingGain(curve, originUs = 0L, awaitCurve = true, windowUs = WINDOW_US).apply(samples, 5, 0L, 200)
        assertArrayEquals(floatArrayOf(1f, 0.75f, 0.5f, 0.375f, 0.25f), leftChannel(samples, 5), 0f)
    }

    @Test
    fun pendingCurveLeavesAudioUnducked() {
        val samples = FloatArray(4) { 1f }
        DuckingGain(CompletableFuture(), originUs = 0L, awaitCurve = false, windowUs = WINDOW_US)
            .apply(samples, 2, 0L, 100)
        assertArrayEquals(FloatArray(4) { 1f }, samples, 0f)
    }

    @Test
    fun audioPastTheCurveEndStaysAtUnity() {
        val curve = CompletableFuture.completedFuture(floatArrayOf(0.5f))
        val samples = FloatArray(4) { 1f }
        DuckingGain(curve, originUs = 0L, awaitCurve = true, windowUs = WINDOW_US).apply(samples, 2, 0L, 100)
        assertArrayEquals(floatArrayOf(0.5f, 1f), leftChannel(samples, 2), 0f)
    }

    private fun leftChannel(interleaved: FloatArray, frames: Int): FloatArray =
        FloatArray(frames) { interleaved[it * 2] }

    private companion object {
        const val WINDOW_US = 10_000L
    }
}
